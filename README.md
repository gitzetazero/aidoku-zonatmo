<div align="center">

<img src="sources/es.zonatmo/res/icon.png" alt="" width="96">

# aidoku-zonatmo

Fuente no oficial de [ZonaTMO](https://zonatmo.org) para [Aidoku](https://aidoku.app)

[![Read in English](https://img.shields.io/badge/Read_in-English-blue?style=for-the-badge)](README.en.md)

[![Aidoku](https://img.shields.io/badge/A%C3%B1adir_a-Aidoku-c42646?style=for-the-badge)](https://gitzetazero.github.io/aidoku-zonatmo/)
[![.aix](https://img.shields.io/badge/Descargar-.aix-3a2f4e?style=for-the-badge)](https://github.com/gitzetazero/aidoku-zonatmo/raw/main/public/es.zonatmo.aix)

</div>

## Instalación

1. Abre la **[web de instalación](https://gitzetazero.github.io/aidoku-zonatmo/)** en tu iPhone o iPad, con Aidoku ya instalado.
2. Toca **Añadir a Aidoku**.
3. En Aidoku, instala **ZonaTMO** desde la lista de fuentes.

<details>
<summary>Instalación manual</summary>

Añade esta URL en Aidoku como lista de fuentes:

```
https://raw.githubusercontent.com/gitzetazero/aidoku-zonatmo/main/public/index.min.json
```

O descarga el [archivo `.aix`](https://github.com/gitzetazero/aidoku-zonatmo/raw/main/public/es.zonatmo.aix) y ábrelo con Aidoku.

</details>

## Funciones

- Búsqueda por título, con orden y filtros de tipo, demografía, estado, autor y género
- Detalles del manga, lista de capítulos (con fecha y grupo) y lector
- Dirección de lectura según el tipo de serie
- Apertura de enlaces de ZonaTMO

## Compilar

Necesitas Rust.

```sh
rustup target add wasm32-unknown-unknown
cargo install --git https://github.com/Aidoku/aidoku-rs aidoku-cli
cd sources/es.zonatmo
aidoku package
```

Para publicar un cambio, sube `version` en `res/source.json`, vuelve a empaquetar y regenera la lista desde la raíz del repositorio:

```sh
aidoku build sources/es.zonatmo/package.aix -o public -n zetazero
cp public/sources/es.zonatmo-v<version>.aix public/es.zonatmo.aix
```

## Aviso legal

- **Sin afiliación.** Este es un proyecto independiente. No está afiliado, respaldado ni patrocinado por ZonaTMO, Aidoku ni ningún autor o editorial. Los nombres y marcas pertenecen a sus respectivos propietarios.
- **No aloja contenido.** Este repositorio contiene solo código fuente y su paquete compilado. No aloja, almacena, sube ni distribuye mangas, imágenes u otras obras de terceros. La app pide el contenido directamente a la web desde el dispositivo del usuario.
- **Sin control sobre terceros.** El autor no gestiona la web y no se responsabiliza de su contenido, legalidad, disponibilidad ni prácticas de privacidad.
- **Responsabilidad del usuario.** Eres responsable de cumplir las leyes de tu país, las condiciones de la web y los derechos de autor. Apoya a los creadores usando las ediciones oficiales.
- **Sin garantía.** El software se ofrece «tal cual». En la medida en que la ley lo permita, el autor no responde de daños ni reclamaciones derivados de su uso. Consulta la [LICENSE](LICENSE).

## Solicitudes de retirada

Si eres titular de derechos o responsable de la web y este proyecto te preocupa, [abre una incidencia](https://github.com/gitzetazero/aidoku-zonatmo/issues). Las solicitudes se revisarán con prontitud.

## Licencia

[MIT](LICENSE). La licencia cubre solo el código de este proyecto, no el contenido al que se accede con él.
