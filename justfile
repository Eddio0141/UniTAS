alias b := build
alias t := test
alias c := clean

default:
  just --list

[group("build")]
[arg("target", long="target")]
[script]
build target="release":
    cd unitas-rs
    cargo build {{ if target == "debug" { "" } else { "--release" } }}
    cd ..

    dotnet build UniTAS -c {{ if target == "release" { "Release" } else if target == "debug" { "Debug" } else { target } }}

    if [ -z ${CARGO_BUILD_TARGET+x} ]; then
        source=""
    else
        source="$CARGO_BUILD_TARGET/"
    fi

    unitas_rs_target=unitas-rs/target/"$source"{{ if target == "debug" { "debug" } else { "release" } }}
    cd "$unitas_rs_target"
    if [ -f "libunitas_rs.so" ]; then
        unitas_rs_file="libunitas_rs.so"
    elif [ -f "unitas_rs.dll" ]; then
        unitas_rs_file="unitas_rs.dll"
    else
        echo "Unknown unitas-rs output file for this build target"
        exit 1
    fi
    unitas_rs_file="${unitas_rs_target}/${unitas_rs_file}"
    cd -

    cp \
        "$unitas_rs_file" \
        UniTAS/Patcher/bin/{{ if target == "release" { "Release" } else if target == "debug" { "Debug" } else { target } }}/BepInEx/patchers/UniTAS

[group("test")]
[arg("target", long="target")]
test-unit target="release": (build target)
    cd unitas-rs && cargo test {{ if target == "debug" { "" } else { "--release" } }}
    dotnet test UniTAS -c {{ if target == "release" { "ReleaseTest" } else if target == "debug" { "DebugTest" } else { target } }}

[group("test")]
[arg("target", long="target")]
test-games target="release" *TESTS: (build target)
    cd test-runner && cargo build --release
    ./test-games.nu {{TESTS}} --target {{ if target == "release" { "Release" } else { target } }}

[group("test")]
[arg("target", long="target")]
test target="release": (test-unit target) (test-games target)

clean:
    dotnet clean UniTAS
    cd unitas-rs && cargo clean
    cd test-runner && cargo clean

[group("packaging")]
[script]
package:
    cd packaging/thunderstore
    if [ ! -d "BepInEx" ]; then
        echo "Place the BepInEx directory in $(pwd)"
        exit 1
    fi

    zip -r ../unitas-thunderstore.zip *
