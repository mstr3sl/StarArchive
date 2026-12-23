# macOS release checklist

Run the build on each architecture or install the second Rust target and build a universal app with the Tauri CLI. See the repository README. Tauri supplies the default native menu, app icon and document association. The Finder open handler accepts the first local URL per event. A Quick Action extension is not included.

For a signed build use a Developer ID Application certificate in the signing keychain. Configure APPLE_SIGNING_IDENTITY and provide notarization credentials through the private build environment (APPLE_ID, APPLE_PASSWORD and APPLE_TEAM_ID). Never commit these values. Run the release build and verify the final bundle on a clean Mac.

    codesign --verify --deep --strict --verbose=2 target/release/bundle/macos/StarArchive.app
    spctl --assess --verbose --type execute target/release/bundle/macos/StarArchive.app
    xcrun stapler validate target/release/bundle/macos/StarArchive.app

Signing and notarization have not been performed.

