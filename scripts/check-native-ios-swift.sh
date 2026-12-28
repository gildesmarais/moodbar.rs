#!/usr/bin/env bash
# Typecheck the iOS Expo module against the C header the pod ships.
#
# Mirrors the CocoaPods build: the pod (DEFINES_MODULE) exposes ios/include/*.h
# through an umbrella-header module that its Swift sources import implicitly.
# ExpoModulesCore is not installed here, so a minimal stub stands in for the
# few Expo symbols the module uses, with the same @_implicitSelfCapture closures.
# Every FFI type and call is checked for real.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
IOS_DIR="$ROOT_DIR/packages/moodbar-native/ios"
SDK="$(xcrun --sdk iphonesimulator --show-sdk-path)"
TARGET="arm64-apple-ios14.0-simulator"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

CRATE_HEADER="$ROOT_DIR/crates/moodbar-native-ffi/include/moodbar_native_ffi.h"
cmp -s "$CRATE_HEADER" "$IOS_DIR/include/moodbar_native_ffi.h" \
  || { echo "ios/include header is stale; copy it from $CRATE_HEADER" >&2; exit 1; }

mkdir -p "$WORK_DIR/pod" "$WORK_DIR/expo"
cp "$IOS_DIR"/include/*.h "$WORK_DIR/pod/"
for header in "$IOS_DIR"/include/*.h; do
  printf '#import "%s"\n' "$(basename "$header")"
done > "$WORK_DIR/pod/MoodbarNative-umbrella.h"
cat > "$WORK_DIR/pod/module.modulemap" <<'EOF'
module MoodbarNative {
  umbrella header "MoodbarNative-umbrella.h"
  export *
}
EOF

cat > "$WORK_DIR/expo/ExpoModulesCore.swift" <<'EOF'
public struct ModuleDefinition { public init() {} }
@resultBuilder public enum ModuleDefinitionBuilder {
  public static func buildBlock(_ parts: Any...) -> ModuleDefinition { ModuleDefinition() }
}
public protocol AnyModule { @ModuleDefinitionBuilder func definition() -> ModuleDefinition }
open class BaseModule { public required init() {} }
public typealias Module = BaseModule & AnyModule
public func Name(_ name: String) -> Any { name }
public func AsyncFunction<R, A0>(_ name: String, @_implicitSelfCapture _ body: @escaping (A0) throws -> R) -> Any { body }
public func AsyncFunction<R, A0, A1>(_ name: String, @_implicitSelfCapture _ body: @escaping (A0, A1) throws -> R) -> Any { body }
public func AsyncFunction<R, A0, A1, A2>(_ name: String, @_implicitSelfCapture _ body: @escaping (A0, A1, A2) throws -> R) -> Any { body }
EOF

swiftc -sdk "$SDK" -target "$TARGET" -emit-module -module-name ExpoModulesCore \
  -emit-module-path "$WORK_DIR/expo/ExpoModulesCore.swiftmodule" "$WORK_DIR/expo/ExpoModulesCore.swift"

swiftc -typecheck -sdk "$SDK" -target "$TARGET" -module-name MoodbarNative -import-underlying-module \
  -I "$WORK_DIR/pod" -I "$WORK_DIR/expo" "$IOS_DIR"/*.swift
echo "iOS Swift module typechecks against ios/include"
