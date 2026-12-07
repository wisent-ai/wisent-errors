// The failure envelope, for JavaScript components.
//
// Two things only: build an envelope whose derived fields cannot be wrong, and
// render it so a reader can find the source. Everything a caller decides --
// where it broke, what the layer below said, which subject it concerns -- is an
// argument. Everything derivable from the code comes from the catalogue.

import {
  CODES,
  FAILURE_POINT_PATTERN,
  FALLBACK,
  SEVERITIES,
  MEANINGS,
  GENERIC_SENTENCES,
  RETRY_EXIT,
  USAGE_EXIT,
  codeOrFallback,
  codeOrNull,
  exitCode,
  fromUpstreamStatus,
  httpStatus,
  isCode,
  operatorSummary,
  outage,
  retryable,
  severity,
  whose as whoseOf,
} from './catalogue/codes.mjs';
import { checkedEnvelopeFields, pointFlaw } from './declared/refusal.mjs';

const FAILURE_POINT = new RegExp(FAILURE_POINT_PATTERN);
/**
 * What the fallback envelope says in a text field the report left out; the
 * absence itself is recorded under that field's `wisent_errors.` note.
 */
const UNSTATED = 'unknown';

export class FailureError extends Error {
  constructor(envelope) {
    super(`${envelope.failure_point}: ${envelope.detail ?? operatorSummary(envelope.error_code)}`);
    this.name = 'FailureError';
    this.envelope = envelope;
  }
}

const optional = (value) => {
  const text = String(value ?? '').trim();
  return text || null;
};

/**
 * Build a failure envelope.
 *
 * `detail` and `impact` are optional and serialize as `null` when absent, rather
 * than disappearing: a stable key set is what makes these lines queryable in a
 * log store, and three products in this fleet have no impact axis at all while
 * two legitimately report a failure with nothing further to say. Making either
 * mandatory buys `impact: "unknown"` and `detail: "unknown"`, which is a worse
 * lie than an absent value. `cause` and `context` are structural and are omitted
 * when there is nothing to put in them.
 *
 * Throws a DeclaredError (a TypeError) on anything malformed, naming the
 * declared cause of `wisent_errors.envelope.build` and what it found. Inside
 * an error path, where throwing destroys the diagnosis being carried, use
 * `failureOrFallback`.
 */
export function failure({ failurePoint, code, service, impact, detail, remedy, cause, context }) {
  const checked = checkedEnvelopeFields({ failurePoint, code, service, detail });
  const envelope = {
    failure_point: checked.point,
    error_code: code,
    service: checked.service,
    impact: optional(impact),
    severity: severity(code),
    retryable: retryable(code),
    outage: outage(code),
    detail: checked.detail,
    remedy: optional(remedy),
  };
  if (cause !== undefined && cause !== null) {
    envelope.cause = cause instanceof FailureError ? cause.envelope : cause;
  }
  if (context !== undefined && context !== null && Object.keys(context).length > 0) {
    envelope.context = { ...context };
  }
  return envelope;
}

/**
 * The same, but it never throws.
 *
 * Reporting a failure must not itself fail: an error path that dies takes the
 * diagnosis with it, which is how hours of an outage end up with no record of
 * why. An unknown code becomes the fallback, and anything malformed is recorded
 * in `context` under a `wisent_errors.` key, so the defect travels in the data
 * instead of becoming an exception raised inside a `catch`.
 */
export function failureOrFallback(stated) {
  // A report naming no field at all is the fallback with every field noted absent.
  const fields = { ...stated };
  const notes = {};

  let point = optional(fields.failurePoint);
  if (point === null) {
    point = UNSTATED;
    notes['wisent_errors.failure_point'] = 'absent';
  } else if (!FAILURE_POINT.test(point)) {
    notes['wisent_errors.failure_point'] = 'malformed';
    const flaw = pointFlaw(point);
    if (flaw !== null) notes['wisent_errors.failure_point_cause'] = flaw.cause;
  }

  let code = fields.code;
  if (!CODES.includes(code)) {
    notes['wisent_errors.error_code'] =
      code === undefined || code === null ? 'absent' : `off-catalogue: ${String(code)}`;
    code = FALLBACK;
  }

  const service = optional(fields.service);
  if (service === null) notes['wisent_errors.service'] = 'absent';

  const envelope = {
    failure_point: point,
    error_code: code,
    service: service === null ? UNSTATED : service,
    impact: optional(fields.impact),
    severity: severity(code),
    retryable: retryable(code),
    outage: outage(code),
    detail: optional(fields.detail),
    remedy: optional(fields.remedy),
  };
  if (fields.cause !== undefined && fields.cause !== null) {
    envelope.cause = fields.cause instanceof FailureError ? fields.cause.envelope : fields.cause;
  }
  const context = { ...(fields.context ?? {}), ...notes };
  if (Object.keys(context).length > 0) envelope.context = context;
  return envelope;
}

/** The same as `failure`, thrown. */
export function raise(fields) {
  throw new FailureError(failure(fields));
}

/**
 * One line for a human, and the envelope for everything else.
 *
 * The sentence answers the only question that decides what the reader does
 * next: ours or theirs. The JSON follows on the same line so grep finds both.
 */
export function render(envelope) {
  const retry = envelope.retryable ? '; retry later' : '; retrying will not help';
  // Whose it is comes from the catalogue, per code: chosen from outage alone,
  // a policy refusal read as a problem with credentials.
  const whose = whoseOf(envelope.error_code);
  return [
    `${operatorSummary(envelope.error_code)} — ${whose}${retry}`,
    // Rendering a failure must not fail either: a context value JSON has no
    // form for (a BigInt) is written as its text.
    JSON.stringify(envelope, (key, value) => (typeof value === 'bigint' ? String(value) : value)),
  ].join(' ');
}

/** Flatten a cause chain, outermost first, for a reader in a hurry. */
export function chain(envelope) {
  const rows = [];
  for (let node = envelope; node; node = node.cause) {
    rows.push(`${node.failure_point} [${node.error_code}] ${node.detail ?? '-'}`);
  }
  return rows;
}

export { genericSentencesIn } from './source.mjs';

export {
  CODES,
  FAILURE_POINT_PATTERN,
  FALLBACK,
  MEANINGS,
  GENERIC_SENTENCES,
  RETRY_EXIT,
  USAGE_EXIT,
  SEVERITIES,
  codeOrFallback,
  codeOrNull,
  exitCode,
  fromUpstreamStatus,
  httpStatus,
  isCode,
  operatorSummary,
  outage,
  retryable,
  severity,
  whoseOf as whose,
};

export {
  anchor,
  catalogue,
  catalogueProblems,
  causeExit,
  causeProblems,
  fix,
  met,
  operationProblems,
  refusal,
  sentence,
  textProblems,
} from './declared/operation.mjs';

export { fill, isPlaceholderName, parts, placeholders, templateProblems, unfilled } from './declared/template.mjs';
export { DeclaredError, pointFlaw } from './declared/refusal.mjs';
export { causeOf } from './cause.mjs';
export { ENVELOPE_BUILD } from './catalogue/failures.mjs';
export {
  CAUSE_ID_PATTERN,
  FIELD_MEANINGS,
  PLACEHOLDER_GRAMMAR,
  PLACEHOLDER_PATTERN,
  PROBES,
  RAW_MESSAGE_NAMES,
  SENTENCES,
  TEST_PATH_PATTERN,
} from './catalogue/declaration.mjs';

export {
  HAZARDS,
  unconfirmed,
  warningAnchor,
  warningDeclarationProblems,
  warningProblems,
  warningSentence,
  warningsCatalogue,
  warningsMarkdown,
} from './declared/warning.mjs';
