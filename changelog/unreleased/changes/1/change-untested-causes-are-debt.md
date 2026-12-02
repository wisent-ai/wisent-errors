### Changed

- **An untested cause says what a test of it needs, and every run prints the debt.**
  `node ci/error-standard.mjs catalogue --repository <dir>` refuses an entry of
  `tests/untested-causes.json` without `needs` (text naming the real component a
  test lacks, or null when only corrupted state, a hand edit, an OS or hardware
  fault or a defect of the program reaches the cause), as
  `wisent_errors.lint.catalogue.untested-listing-malformed`. Every run over a
  repository that lists untested causes prints the register: how many wait on a
  real component and each component with its tests (`debt` in `--json`). On
  2026-11-28 Skarbiec's sign-in success path and its hold of a sign-in that ended
  without a grant sat in that list "for want of a subscription account that is not
  the operator's", every suite stayed green, and 16 subscriptions stood signed out;
  nothing had said that path was never run. The schema and the register are
  documented in `docs/maintaining/layout-and-checks.md`, "Untested causes are debt".
  Proved by `tests/lint/catalogue.mjs::catalogue_holds_a_products_listing_and_checkout_to_the_declaration_rules`.
