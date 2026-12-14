- Dependents name a version, never a commit. `package.json`, the rust package in
  `pakiety.json` and `python/pyproject.toml` state `2.6.38`, the version the queue
  counts the next landed commit to from the newest tag. Before, all three said
  `1.0.0`, below the `2.6.x` tags, so every npm `#semver:` range installed as
  invalid. The manifest's reason and `docs/maintaining/pinning.md` give the
  forms dependents use: npm `#semver:^2.6.38`, kompilator `version "2.6"`, pip
  `@2.6.38` and SwiftPM `from: "2.6.38"`. No test holds
  the three equal: what would prove it is a dependent resolving the pushed tag
  through npm, kompilator and pip, which runs only once the tag exists.
