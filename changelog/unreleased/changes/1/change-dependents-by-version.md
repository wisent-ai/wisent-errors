- Dependents name a version, never a commit. `package.json`, `rust/Cargo.toml` and
  `python/pyproject.toml` state `2.6.38`, the version after the newest tag. Before,
  all three said `1.0.0`, below the `2.6.x` tags, so every npm `#semver:` range
  installed as invalid. `.wisent-release.json` declares `version_source` (the
  `package.json` version the queue cuts tags from). Its reason and
  `docs/maintaining/pinning.md` give the forms dependents use: npm
  `#semver:^2.6.38`, cargo `version = "2.6"`, pip `@2.6.38` and SwiftPM
  `from: "2.6.38"`. Proved by
  `tests/version/manifests.mjs::every_manifest_states_the_version_package_json_states_which_the_tags_are_cut_from`.
