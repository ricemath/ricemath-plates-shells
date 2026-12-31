Repair the assistant checker's reported Pyright attribute-access errors.
Read the repository plan and rules, then inspect the existing checker and lint configuration.
Keep the supplied checker behavior and validate with focused lint and assistant checks.
Do not run the full gate; the factory runs it after this attempt.
Reproduced the two Pyright errors; replaced the unchecked attribute call with a callable lookup. Next: lint and assistant regression checks.
