# Depending by version, and the codes the catalogue holds

How a consumer names the version it depends on, and why the catalogue holds
the codes it holds.

## Depend on a version

Every consumer names a version range in its own dependency spec, never a
commit; its lockfile records the exact resolution.

```
npm    "@wisent/errors": "github:wisent-ai/wisent-errors#semver:^2.6.38"
cargo  wisent-errors = { git = "https://github.com/wisent-ai/wisent-errors", version = "2.6" }
pip    wisent-errors @ git+https://github.com/wisent-ai/wisent-errors@2.6.38#subdirectory=python
spm    .package(url: "https://github.com/wisent-ai/wisent-errors.git", from: "2.6.38")
```

The versions are the tags: `<major>.<minor>.<patch>` with no prefix. Stado's
queue tags the commit it lands with the version counted along `main`'s first
parents from the newest version tag (a library other products' locks depend
on is tagged with nothing declared); a tag, once pushed, never moves.
`package.json`, the rust package in `pakiety.json` and `python/pyproject.toml`
state that version (`tests/version/manifests.mjs` holds them equal), so npm's
`#semver:` range, which picks a tag and then checks the installed
`package.json`, and kompilator's `version` requirement, which checks the
crate's version at the git source, both read a version that matches the tag.
Each change that lands moves the patch number by one in all three; a change to
the catalogue, the schema or a derivation moves the minor or major part, by a
tag its maintainers push.

Consumers may sit on different versions, and that is stated rather than
tidied: a consumer moves its range up when the change it would pick up touches
something it calls, and proves that change before moving. The catalogue, the
schema and the derivations are what every consumer must agree on; a version
that changes none of them is inert for a consumer that never calls what it
added. A lockfile stops a checkout from drifting between installs.

## The eighth code, decided

`oko-desktop` and `wisent-ios` each invented `offline`: retryable, `warning`, and
deliberately not an outage, because a device with no signal must not tell its owner
our infrastructure is down. Two independent inventions clear this package's own bar
for adding something, and adding it would be additive — no consumer emits it, so no
behaviour would move, and both clients could delete about six lines each.

It is still not in the catalogue, for one reason. `http_status` and `exit_code` are
derived for every code, and neither applies to a code no server can observe and no
command can exit with. Putting invented values there is the exact shape of the four
rules this package had to withdraw on its first day. Both clients keep `offline`
beside the seven with the reason written next to it, which costs six lines twice and
invents nothing.

That changes if a third product needs it, or if the catalogue grows a way to say
"this derivation does not apply".

