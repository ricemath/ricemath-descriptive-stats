# One lint script for the languages other than Rust and Python, and its test with false linters.
step "lint script: tools/lint.sh --all"
sh tools/lint.sh --all

step "lint script test: changed languages only, exit 1 with a finding, missing tool is an error"
(
    root=$PWD
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    mkdir -p "$tmp/repo/tools" "$tmp/bin" "$tmp/home" "$tmp/repo/go" "$tmp/repo/ada"
    cp "$root/tools/lint.sh" "$tmp/repo/tools/lint.sh"
    # False linters: each one exits 0, except golangci-lint, which exits with the number in the file "$tmp/go-status".
    for t in gofmt go gnatcheck; do printf '#!/bin/sh\nexit 0\n' >"$tmp/bin/$t"; done
    printf '#!/bin/sh\nexit "$(cat "%s/go-status")"\n' "$tmp" >"$tmp/bin/golangci-lint"
    for t in gofmt go gnatcheck golangci-lint; do chmod +x "$tmp/bin/$t"; done
    echo 0 >"$tmp/go-status"
    cd "$tmp/repo"
    git init -q .
    git config user.email t@example.invalid
    git config user.name t
    echo x >go/a.go
    echo x >ada/p.gpr
    git add -A
    git commit -q -m base
    git update-ref refs/remotes/origin/main HEAD
    run() { HOME="$tmp/home" PATH="$tmp/bin:/usr/bin:/bin" sh tools/lint.sh "$@"; }

    out=$(run 2>&1) || fail "lint script test: clean branch must exit 0"
    case $out in *"lint:"*) fail "lint script test: clean branch must name no language" ;; esac

    echo y >go/new.go
    out=$(run 2>&1) || fail "lint script test: new go file must exit 0"
    case $out in *"lint: go is done"*) ;; *) fail "lint script test: new go file must lint go" ;; esac
    case $out in *"lint: ada"*) fail "lint script test: new go file must not lint ada" ;; esac

    echo 1 >"$tmp/go-status"
    st=0
    out=$(run 2>&1) || st=$?
    [ "$st" -eq 1 ] || fail "lint script test: finding must exit 1"
    case $out in *"lint: go has findings"*) ;; *) fail "lint script test: finding must name go" ;; esac

    rm "$tmp/bin/golangci-lint"
    st=0
    out=$(run go 2>&1) || st=$?
    [ "$st" -ne 0 ] || fail "lint script test: missing tool must fail"
)
