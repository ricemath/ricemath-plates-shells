# Worker notes PLATES-BUILD-OUTPUT-IS-NOT-TRACKED
- Plan: git rm -r --cached ada/obj (keeps files on disk), add obj/ to ada/.gitignore, change no source or tests.
- Then run tools/gate.sh and confirm git status is clean after a build.
- committed untrack + ignore
- 2026-12-23T14:32:08Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: ada/.gitignore, ada/obj/ricemath_plates_shells-dome.adb.stderr, ada/obj/ricemath_plates_shells-dome.adb.stdout, ada/obj/ricemath_plates_shells-dome.ali, ada/obj/ricemath_plates_shells-dome.o, ada/obj/ricemath_plates_shells-generic_float.adb.stderr, ada/obj/ricemath_plates_shells-generic_float.adb.stdout, ada/obj/ricemath_plates_shells-generic_float.ali, ada/obj/ricemath_plates_shells-generic_float.o, ada/obj/ricemath_plates_shells-levy.adb.stderr, ada/obj/ricemath_plates_shells-levy.adb.stdout, ada/obj/ricemath_plates_shells-levy.ali.
