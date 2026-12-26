<div align="center">

<img src="sources/es.zonatmo/res/icon.png" alt="" width="96">

# aidoku-zonatmo

Unofficial [ZonaTMO](https://zonatmo.org) source for [Aidoku](https://aidoku.app)

[![Leer en español](https://img.shields.io/badge/Leer_en-Espa%C3%B1ol-red?style=for-the-badge)](README.md)

[![Aidoku](https://img.shields.io/badge/Add_to-Aidoku-c42646?style=for-the-badge)](https://gitzetazero.github.io/aidoku-zonatmo/)
[![.aix](https://img.shields.io/badge/Download-.aix-3a2f4e?style=for-the-badge)](https://github.com/gitzetazero/aidoku-zonatmo/raw/main/public/es.zonatmo.aix)

</div>

## Installation

1. Open the **[install page](https://gitzetazero.github.io/aidoku-zonatmo/)** (in Spanish) on your iPhone or iPad, with Aidoku already installed.
2. Tap **Añadir a Aidoku** (Add to Aidoku).
3. In Aidoku, install **ZonaTMO** from the source list.

<details>
<summary>Manual installation</summary>

Add this URL in Aidoku as a source list:

```
https://raw.githubusercontent.com/gitzetazero/aidoku-zonatmo/main/public/index.min.json
```

Or download the [`.aix` file](https://github.com/gitzetazero/aidoku-zonatmo/raw/main/public/es.zonatmo.aix) and open it with Aidoku.

</details>

## Features

- Search by title, with sort, type, demography, status, author and genre filters
- Manga details, chapter list (with dates and scanlation groups) and reader
- Reading direction set by series type
- Opens ZonaTMO links

## Building

Requires Rust.

```sh
rustup target add wasm32-unknown-unknown
cargo install --git https://github.com/Aidoku/aidoku-rs aidoku-cli
cd sources/es.zonatmo
aidoku package
```

To publish a change, bump `version` in `res/source.json`, package again, and rebuild the list from the repository root:

```sh
aidoku build sources/es.zonatmo/package.aix -o public -n zetazero
cp public/sources/es.zonatmo-v<version>.aix public/es.zonatmo.aix
```

## Disclaimer

- **No affiliation.** This is an independent project. It is not affiliated with, endorsed by or sponsored by ZonaTMO, Aidoku or any author or publisher. All names and trademarks belong to their respective owners.
- **No content hosted.** This repository contains only source code and its compiled package. It does not host, store, upload or distribute any manga, images or other third-party works. The app requests content directly from the website to the user's device.
- **No control over third parties.** The author does not operate the website and is not responsible for its content, legality, availability or privacy practices.
- **User responsibility.** You are responsible for complying with the laws of your country, the website's terms and the rights of copyright holders. Please support creators by using official releases.
- **No warranty.** The software is provided "as is". To the extent permitted by law, the author is not liable for any damage or claim arising from its use. See [LICENSE](LICENSE).

## Takedown requests

If you are a rights holder or the website's operator and have a concern about this project, please [open an issue](https://github.com/gitzetazero/aidoku-zonatmo/issues). Requests will be reviewed promptly.

## License

[MIT](LICENSE). The license covers this project's code only, not any content accessed through it.
