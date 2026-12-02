xentool is a microtonal controller application by Tobias (@mcleinn). It runs on a
computer or Raspberry Pi and connects expressive controllers to host instruments.
The upstream project documents Windows, Linux and macOS; requirements depend on
the selected controller backend and audio software.

## OpenXen compatibility

The [OpenXen DIY keyboard](https://maru.audio/hardware/@mcleinn/openxen) has five
56-key Hall-effect modules. xentool's experimental OpenXen backend reads their
USB HID analog stream, maps key travel to musical expression and sends lighting
commands back. The keyboard's module firmware remains a separate component.

The upstream [OpenXen backend guide](https://github.com/mcleinn/xentool/blob/main/README.md#openxen-backend)
documents `.otn` layouts, board order and serial-number pinning. `xentool serve`
plays a selected layout; `xentool boards` identifies modules and can correct their
order. Follow that guide and the [OpenXen project](https://github.com/mcleinn/openxen)
for matching firmware, setup and testing. This compatibility is documented by the
upstream source and remains experimental; it is not a Maru hardware test result.

## Other controller backends

xentool also includes Exquis and Wooting backends. The [upstream README](https://github.com/mcleinn/xentool/blob/main/README.md)
explains their layouts, expressive MIDI routing, tuning modes and platform setup.
Their presence does not establish compatibility with every Wooting model or
controller revision.

## Tuning, layouts and instruments

The application provides pitch-bend or MTS-ESP tuning according to the backend,
LED layouts, a browser HUD and a layout editor. Optional SuperCollider instruments
and studio controls are documented upstream. The local control API exposes setup,
keys, events, notes, layouts and lighting for companion applications, including
the [OpenXen tutor](https://github.com/mcleinn/openxen/blob/main/docs/tutor.md).

## Get the software

Use the [source repository and installation instructions](https://github.com/mcleinn/xentool#install).
This listing does not provide a Maru runtime bundle or a firmware-flashing action.
No binary release or software licence is inferred from the Cargo package version;
consult the repository owner for licence terms.
