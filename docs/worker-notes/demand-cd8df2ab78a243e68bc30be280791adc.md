I will check the retained implementation against the packet and its narrow scope.
I will verify that PROVENANCE.md matches the base and that the two test edits stay within the owner authorization.
I will inspect the local pinned workflow copies and run focused checks, then tools/gate.sh.
I will retain the existing plan, branch, fixtures, and publish job.
The retained diff matches the revised authorization: PROVENANCE.md equals the merged source head; the Python test updates old workflow assertions; sverif adds Python startup skips. I will validate the existing implementation before making further edits.
Focused workflow and child-error tests passed. Found one remaining direct Python binding test without the required startup guard; added the existing helper check within the authorized sverif change. Pinned source copies and the original publish job match byte for byte.
