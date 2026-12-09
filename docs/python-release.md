# Release of the Python package pyrmathplatesshells

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v<version>` is pushed. Nothing is uploaded by a merge or by a push to a branch. The upload uses PyPI
trusted publishing: the workflow holds no token and no secret.

## One-time setup: the trusted publisher

Before the first tag, add a trusted publisher on PyPI for the project `pyrmathplatesshells` with these fields:

| Field | Value |
| --- | --- |
| PyPI project | `pyrmathplatesshells` |
| Owner | `ricemath` |
| Repository | `ricemath-plates-shells` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |

## Release steps

1. Bump `version` in `python/pyproject.toml` (the tag must match it exactly).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.1`. The Python version follows the crate version: the first PyPI release is 0.1.1 and its tag is `py-v0.1.1`.
4. The job `publish` checks that the version of `python/pyproject.toml` equals the tag without `py-v`,
   checks that every file in `dist` starts with `pyrmathplatesshells-`, and then uploads them with
   `pypa/gh-action-pypi-publish`.

A tag `v*` (the Rust release) does not start this workflow.
