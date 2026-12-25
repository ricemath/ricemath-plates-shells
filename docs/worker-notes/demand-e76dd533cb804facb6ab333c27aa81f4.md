# Worker notes: PLATES-USER-PAGES-HAVE-NO-INTERNAL-TEXT

- Plan: rewrite the citation lines in the 10 spec files and the one src comment (no code change), then add tools/check_user_text.py with a self-test and a gate step.
- Why: the review failed on the gate, because the new checker lacked type annotations (ruff baseline). Fix that by writing the checker to the lint standard.
- Only focused tests run in this session; the whole gate is not run here.
