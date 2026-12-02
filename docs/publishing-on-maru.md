# Publish xentool on Maru

[xentool on Maru](https://maru.audio/firmwares/@mcleinn/xentool) is the software
entry linked to the [OpenXen hardware](https://maru.audio/hardware/@mcleinn/openxen).
See the [Maru homepage](https://maru.audio) and [publishing page](https://maru.audio/publish)
for the platform's entry points.

## What the files describe

`.maru/listing.json` contains a `firmwares` entry with kind `controller-app`:
xentool runs on a computer or Raspberry Pi and communicates with the keyboard.
`firmware.devices` references the existing OpenXen hardware ID, not a new device.
`docs/maru-guide.md` is the selected About document.

`maru.config.json` uses `type: firmware` to select the metadata publication route.
It does not convert the Rust application into firmware flashed onto a device or
into a Maru JavaScript controller-app bundle. There is no authored release asset
or installation admission in this integration.

## Publish by hand

Install Node.js 22.12 or later, then install the optional development dependency:

```sh
npm install --ignore-scripts
npm exec -- maru login
npm run maru:check
npm run maru:publish
npm run maru:status
```

Link the owner's GitHub account at [Connections](https://maru.audio/account/connections)
and claim the existing [@mcleinn profile](https://maru.audio/@mcleinn) before the
first owner publication. The existing firmware record belongs to that identity;
another signed-in account cannot take it by running the command from this fork.

The publish script validates the manifest, reads the current publication version,
and uses `maru publish . --kind firmware --expected-version <version>`.
`maru listing publish` is a different repository-import route and does not publish
these firmware entries. The firmware command submits the selected local guide
and metadata, so review and commit them before publishing. It does not build or
flash the Rust application. Status reads the current publication.

The helper uses version zero for the first author publication and the status
version for subsequent updates. The server still checks ownership and rejects
concurrent changes; the helper does not retry a conflict automatically. To check
the authenticated publication without changing it, run
`npm run maru:publish -- --dry-run`.

## Optional CI

`docs/maru-listing.workflow.yml.example` is inactive outside `.github/workflows`.
No job is registered by this PR. To enable automatic updates deliberately:

1. Create a Maru token at [Access tokens](https://maru.audio/account/tokens) with
   `modules:publish`, the permission required by Maru's firmware publication
   service. A `listings:publish`-only token does not authorize this route.
   Save it as the upstream repository's Actions secret `MARU_TOKEN`.
2. Install and commit the supported CLI's `package-lock.json`, then copy the
   template to `.github/workflows/maru-listing.yml` and commit that file.
3. Run the workflow manually for the first publication.

Once installed, the workflow runs for relevant pushes to main or manual runs.
No enablement variable is required. Setting the optional repository variable
`MARU_LISTING_ENABLED=false` skips its job before a runner starts. The repository
condition prevents a fork from running it, and there is no pull-request trigger.
The owner's token lets merged edits publish under the same owner; collaborators'
GitHub editing rights alone do not change Maru ownership or grant them a token.

The CLI is an exact development dependency. Update it deliberately with
`npm install --save-dev --save-exact maruaudio@VERSION --ignore-scripts`, commit the
lockfile, and run `npm run maru:check` before using that version in CI.
