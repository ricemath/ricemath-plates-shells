# Worker notes PLATES-BUILD-OUTPUT-IS-NOT-TRACKED
- Plan: git rm -r --cached ada/obj (keeps files on disk), add obj/ to ada/.gitignore, change no source or tests.
- Then run tools/gate.sh and confirm git status is clean after a build.
- committed untrack + ignore
