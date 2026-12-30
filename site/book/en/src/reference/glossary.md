# Glossary and versions

| Term | Meaning |
|---|---|
| [DroidLoom](../start/droidloom.md) | Runs Android apps on Linux. Runtime starts the system, image supplies its contents |
| [Presenter](../help/startup.md) | Displays the Android window. Starr's version adds controls |
| [Canvas](../editor/canvas.md) | App area used as the reference for saved positions |
| [Slot](../layouts/local.md) | Storage for one layout |
| [Tap](../editor/tap.md) | A touch at a chosen point |
| [Stick](../editor/stick.md) | Movement control area |

## Which versions work together?
| Starr | DroidLoom pair on Arch |
|---|---|
| 0.5.5-5 | 0.1.0-63 or later with compatible interfaces. The ABI 10 presenter is built from DroidLoom 0.1.0-75. We verified ABI 10 on 0.1.0-75 |
| 0.5.5-4 | 0.1.0-63 or later with compatible interfaces. We verified ABI 9 on 0.1.0-63 through 0.1.0-67 and ABI 10 on 0.1.0-68 through 0.1.0-71 and 0.1.0-73 |
| 0.5.5-3, 0.5.5-2, 0.5.2-1, 0.5.1-1, 0.5.0-1, 0.4.4-1 | 0.1.0-63 or later with compatible interfaces and ABI 9 |
| 0.4.3-1 | 0.1.0-64 or 0.1.0-63 |
| 0.4.1-1 | 0.1.0-64 or 0.1.0-63 |

Both components must match. There are no Windows or macOS packages. Layouts depend on button positions, so check them after rotating the window. Consult the [changelog](SITE/changelog/) and [system requirements](../start/compatibility.md). For help, [describe the issue](../help/diagnostics.md).
