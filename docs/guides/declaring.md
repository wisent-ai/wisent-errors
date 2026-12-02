# Declaring a functionality and its causes

What an `Operation`'s fields mean, everything one declaration is shown as, the
rules every runtime holds a declaration to, and how JavaScript, Python and Swift
declare the same. The [README](../../README.md#every-functionality-declares-how-it-fails)
shows a declaration.

`entries` are every way a user or a program starts the functionality, as they
meet it. `uses` are the functionalities it runs: their causes are met here
without being declared again (`Operation::met` lists them all, each with the
functionality that declares it). A functionality only others run names no
entry; one made only of what it uses declares no cause of its own.

One declaration gives everything a cause is shown as, so none of them can say
something the others do not:

- the refusal: `Cause::sentence(values)` is `<what failed>: <cause>; observed:
  <state>`, `Cause::fix(values)` the remedy and `Cause::refusal(values)` both
  as one line, `{name}` filled from the values the raising code supplies;
- the error a product raises: `Declared::new(cause, values)` keeps the cause
  and the values, displays `Cause::refusal`, and `Declared::in_chain(error)`
  finds it beneath the errors that wrap it, `Declared::code(operations)` its
  full id `<functionality>.<cause>` (JavaScript: `DeclaredError`);
- the envelope: `Cause::failure(point, service, values)` with `detail`,
  `remedy` and `context.cause` set, and any placeholder the raising code
  gave no value for named in `context["wisent_errors.unfilled"]`;
- the exit status: `Cause::exit_code(product_failure_exit)` is
  `Code::USAGE_EXIT` (2) for a usage refusal, `Code::RETRY_EXIT` (69) for a
  retryable code and the product's own status otherwise;
- the listing a product prints from `<product> errors list|show`
  (`Operation::to_json`: `operation`, `entries`, `uses`, `summary`, `docs`,
  `causes`) and its documentation page (`Operation::markdown`), one anchored
  entry per cause, so every refusal is on the page verbatim.

`Operation::problems` refuses a declaration that is not one, in the sentences
[catalogue/declaration.json](../../catalogue/declaration.json) states once for every
runtime: a cause without its test (`tests/<area>/<file>::<name>`), an empty or
generic `failed`, `cause`, `observed` or `remedy`, a cause declared `unknown`,
a retryable usage refusal, a duplicate id, an empty entry, a functionality
that uses itself, one with no cause and nothing it uses, a page that is not
https, and three that make a refusal say less than it should:

- **a placeholder the renderer never fills.** A placeholder is `{name}`: a
  lowercase letter, then lowercase letters, digits and `_`. `{value:?}`,
  `{error:#}`, `{Path}`, `{deal.title}`, a `{` nothing closes and a `}`
  nothing opened are kept as written, so a reader would see them; each is
  refused, naming the cause, the field, the placeholder and the name to write;
- **raw text where the declaration's own words belong.** `{error}`, `{problem}`,
  `{message}`, `{body}`, `{stderr}` and the other names the layer below's
  answer is passed under belong in `observed`; in `failed`, `cause` or
  `remedy` they are refused;
- **a cause that is only what it wraps.** A `cause` with no word outside its
  placeholders (`{error}`, `{code}: {reason}`) says nothing of why.

`catalogue_problems` reads a product's whole catalogue: a functionality
declared twice, one using a functionality the catalogue does not list, and one
nothing starts.

JavaScript (`@wisent/errors`), Python (`wisent_errors`) and Swift
(`WisentErrors`) declare the same `Operation`s and `Cause`s and hold them to the
same rules with the same sentences: `fill`, `placeholders`, `unfilled`,
`templateProblems` / `template_problems`, `causeProblems` / `Cause.problems`,
`operationProblems` / `Operation.problems`, `catalogueProblems` /
`catalogue_problems`, and the catalogue JSON `Operation::to_json` prints. The
four read a template the same way and are tested against the same probes. A
product keeps no copy of these rules of its own.

JavaScript also says why a caught value failed, as one line a refusal's
observed state or a log carries: `causeOf(error)` is the message followed by
each `cause` under it, said once, or a value that is no Error as text (an
object as its JSON), so a failed `fetch` names the refused connection instead
of only "fetch failed".
