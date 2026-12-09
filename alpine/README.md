# Alpine Remote jump client

This fork builds RustDesk as **Alpine Remote**: an incoming-only support client with the
Alpine Remote servers built in. People using it can be helped, but can't connect out,
change settings, use an address book or sign in.

The settings live in `custom.json` and are compiled in (see `load_custom_client` in
`src/common.rs`). They are applied the same way RustDesk applies a signed `custom.txt`:

- `app-name`: the product name (also used for the install folder, service and config folder)
- `conn-type: incoming`: the small "receive support only" window
- `disable-settings`, `disable-ab`, `disable-account`: hide those parts
- `override-settings`: ID/relay server, key and API server, which can't be changed in the app

A Windows file name of the form `AlpineRemote--<config>.exe` still overrides the API URL, which
the portal uses to tie a download to a support invitation.

Build: Actions → **Flutter Nightly Build** → Run workflow. The Windows exe is published to the
`nightly` release of this fork (unsigned unless signing secrets are configured).
