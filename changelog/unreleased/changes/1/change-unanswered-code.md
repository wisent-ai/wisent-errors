- The code for an upstream that gave no answer is `unanswered` (Rust
  `Code::Unanswered`, Swift `.unanswered`, JavaScript and Python
  `'unanswered'`), summarised as "an upstream did not answer". It is still
  retryable, still our outage, still severity `error`, still HTTP 504 at our
  edge, and still what an upstream's 408 and 504 are read as. Every runtime
  and the schema name it the same; a reader that meets the former code's
  word parses it as no code of the catalogue.
