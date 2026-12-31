#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and a false linter.
# The test needs no real tool. When tools/lint.sh is not there (the unpacked crate file), it passes.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
if [ ! -f "$root/tools/lint.sh" ]; then echo "lint script test: tools/lint.sh is not here, skipped"; exit 0; fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/repo/tools" "$tmp/repo/go" "$tmp/repo/perl" "$tmp/bin"
cp "$root/tools/lint.sh" "$tmp/repo/tools/lint.sh"
# The false linter: it fails when the file FAIL is in the folder of the language, and it passes else.
for tool in gofmt go golangci-lint perlcritic podchecker; do
    printf '#!/bin/sh\n[ ! -e FAIL ] && [ ! -e go/FAIL ] || { echo "finding"; exit 1; }\n' >"$tmp/bin/$tool"
    chmod +x "$tmp/bin/$tool"
done
cd "$tmp/repo"
git init -q .
git config user.email t@example.invalid
git config user.name t
echo x >go/a.go
echo x >perl/a.pm
git add -A
git commit -qm base
git update-ref refs/remotes/origin/main HEAD
run() { PATH="$tmp/bin:/usr/bin:/bin" HOME="$tmp/home" sh tools/lint.sh "$@"; }

# 1. A clean branch: no language is named.
out=$(run) || { echo "FAIL: clean branch exits not 0"; exit 1; }
case $out in *"lint:"*) echo "FAIL: clean branch names a language: $out"; exit 1 ;; esac

# 2. A new file that is not in git: only this language is linted.
echo y >go/new.go
out=$(run) || { echo "FAIL: new file run exits not 0: $out"; exit 1; }
case $out in *"lint: go is done"*) ;; *) echo "FAIL: go is not linted: $out"; exit 1 ;; esac
case $out in *perl*) echo "FAIL: perl is linted: $out"; exit 1 ;; esac

# 3. A finding: exit 1 and the name of the language.
touch go/FAIL
if out=$(run); then echo "FAIL: finding exits 0"; exit 1; fi
case $out in *"lint: go has findings"*) ;; *) echo "FAIL: go is not named: $out"; exit 1 ;; esac

# 4. A tool that is missing is an error.
rm -f "$tmp/bin/golangci-lint" go/FAIL
if run go >/dev/null 2>&1; then echo "FAIL: a missing tool passes"; exit 1; fi
# 5. Ada keeps an existing project path and adds the installed AUnit directory.
mkdir ada
printf 'project Check is end Check;\n' >ada/check.gpr
git add ada/check.gpr
cat >"$tmp/bin/gnatcheck" <<'EOF'
#!/bin/sh
case "${GPR_PROJECT_PATH-}" in
    */lint-test-projects*) ;;
    *) echo "existing Ada project path was lost"; exit 1 ;;
esac
if [ -d /usr/share/gpr ]; then
    case "$GPR_PROJECT_PATH" in
        /usr/share/gpr:*) ;;
        *) echo "installed AUnit project path is missing"; exit 1 ;;
    esac
fi
EOF
chmod +x "$tmp/bin/gnatcheck"
export GPR_PROJECT_PATH=/lint-test-projects
out=$(run ada) || { echo "FAIL: Ada project search path: $out"; exit 1; }
case $out in *"lint: ada is done"*) ;; *) echo "FAIL: Ada was not linted: $out"; exit 1 ;; esac
echo "lint script test: ok"
