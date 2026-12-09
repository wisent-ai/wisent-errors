//! The server's answers: each JSON-RPC line read, initialize, ping,
//! tools/list and tools/call answered, and a tool run through the program.

use super::*;

fn result(id: &Value, value: Value) -> String {
    json!({"jsonrpc": JSONRPC, "id": id, "result": value}).to_string()
}

fn failure(id: &Value, code: i64, message: &str) -> String {
    json!({"jsonrpc": JSONRPC, "id": id, "error": {"code": code, "message": message}}).to_string()
}

/// A tool's result: what the command said, and whether it refused.
fn said(text: &str, refused: bool) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": refused})
}

impl<P: Program> Server<P> {
    /// The server of `surface`, its tools declared from `command` (the
    /// product's `CommandLine::command()`), each run by `program`.
    pub fn new(surface: &Surface, command: &argumenty::Command, program: P) -> Server<P> {
        Server {
            surface: *surface,
            // fallback: a command line declared without a version serves as version 0
            version: command.get_version().unwrap_or("0").to_owned(),
            tools: tools::declare(command, surface),
            program,
        }
    }

    /// Every tool declared, those only a person may run among them
    /// (`Tool::person`), which `tools/list` leaves out.
    pub fn tools(&self) -> &[Tool] {
        &self.tools
    }

    /// A refusal of the server's own as a tool's result, in the envelope
    /// the surface declares.
    fn refused(&self, refusal: &Declared) -> Value {
        // fallback: an envelope that cannot be written as JSON is said as its sentence
        let text = dane::to_string(&(self.surface.envelope)(refusal)).unwrap_or_else(|_| refusal.to_string());
        said(&text, true)
    }

    /// The line to answer one line read with; none for a notification,
    /// which is never answered.
    pub fn answer(&self, line: &str) -> Option<String> {
        let request: Value = match dane::from_str(line) {
            Ok(request) => request,
            Err(error) => {
                let message = format!("the line is not JSON ({error}); send one JSON-RPC 2.0 request a line");
                return Some(failure(&Value::Null, PARSE_ERROR, &message));
            }
        };
        let Some(object) = request.as_object() else {
            let message = format!("a request is a JSON object, not {request}; send {{\"jsonrpc\": \"2.0\", \"id\": 1, \"method\": \"tools/list\"}}");
            return Some(failure(&Value::Null, INVALID_REQUEST, &message));
        };
        let Some(method) = object.get("method").and_then(Value::as_str) else {
            // fallback: a request that names no id is answered under the null id, as JSON-RPC has it
            let id = object.get("id").cloned().unwrap_or(Value::Null);
            return Some(failure(&id, INVALID_REQUEST, &format!("the request names no method as text; {SERVED}")));
        };
        let id = object.get("id")?;
        Some(match method {
            "initialize" => result(
                id,
                json!({
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": self.surface.id, "version": self.version},
                }),
            ),
            "ping" => result(id, json!({})),
            "tools/list" => {
                let listed: Vec<Value> = self.tools.iter().filter(|tool| !tool.person).map(Tool::listed).collect();
                result(id, json!({"tools": listed}))
            }
            "tools/call" => match self.called(object.get("params")) {
                Ok(value) => result(id, value),
                Err(message) => failure(id, INVALID_PARAMS, &message),
            },
            other => failure(id, METHOD_NOT_FOUND, &format!("method not found: {other}; {SERVED}")),
        })
    }

    /// One `tools/call`: the tool's result, or what makes the params no
    /// call of a tool this server has.
    fn called(&self, params: Option<&Value>) -> Result<Value, String> {
        let Some(params) = params.and_then(Value::as_object) else {
            return Err("params must be an object naming the tool; send {\"name\": <tool>, \"arguments\": {...}}".to_owned());
        };
        let Some(name) = params.get("name").and_then(Value::as_str) else {
            return Err("params.name must be the name of a tool as text; name one tools/list lists".to_owned());
        };
        let Some(tool) = self.tools.iter().find(|tool| tool.name == name) else {
            let served: Vec<&str> = self.tools.iter().map(|tool| tool.name.as_str()).collect();
            return Err(format!("unknown tool: {name}; {} serves {}", self.surface.id, served.join(", ")));
        };
        let none = Map::new();
        let arguments = match params.get("arguments") {
            None | Some(Value::Null) => &none,
            Some(Value::Object(arguments)) => arguments,
            Some(other) => return Err(format!("params.arguments must be an object of the tool's arguments, not {other}")),
        };
        Ok(self.run(tool, arguments))
    }

    /// Run `tool`'s command with `arguments` and say what it said.
    fn run(&self, tool: &Tool, arguments: &Map) -> Value {
        let words = match tool.command_words(arguments) {
            Ok(words) => words,
            Err(refusal) => return self.refused(&refusal),
        };
        let command = format!("{} {}", self.surface.id, words.join(" "));
        let named: [(&'static str, &str); 3] = [("command", &command), ("tool", &tool.name), ("product", self.surface.id)];
        let ran = match self.program.run(&words) {
            Ok(ran) => ran,
            Err(error) => {
                let answer = error.to_string();
                return self.refused(&Declared::new(&PROGRAM_UNRUN, &[named[0], named[1], named[2], ("answer", &answer)]));
            }
        };
        let (out, err) = (ran.stdout.trim(), ran.stderr.trim());
        if ran.status == Some(0) {
            return said(out, false);
        }
        // A refusal printed as JSON is on stdout; the command line's own
        // usage refusals are printed on stderr.
        if !out.is_empty() {
            return said(out, true);
        }
        if !err.is_empty() {
            return said(err, true);
        }
        let status = match ran.status {
            Some(status) => format!("exit status {status}"),
            None => "ended by a signal".to_owned(),
        };
        self.refused(&Declared::new(&PROGRAM_SILENT, &[named[0], named[1], ("status", &status)]))
    }
}
