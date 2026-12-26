# aidoku-zonatmo

Fuente no oficial de [ZonaTMO](https://zonatmo.org) para [Aidoku](https://aidoku.app).

## Instalación

En Aidoku, añade esta URL como lista de fuentes:

```
https://raw.githubusercontent.com/gitzetazero/aidoku-zonatmo/main/public/index.min.json
```

O descarga el `.aix` de [`public/sources`](public/sources) y ábrelo con Aidoku.

## Funciones

- Búsqueda por título
- Detalles, capítulos y lector
- Apertura de enlaces de ZonaTMO

Todavía no incluye filtros.

## Compilar

Necesitas Rust con el target `wasm32-unknown-unknown`.

```sh
rustup target add wasm32-unknown-unknown
cargo install --git https://github.com/Aidoku/aidoku-rs aidoku-cli
cd sources/es.zonatmo
aidoku package
```

Para publicar un cambio, sube `version` en `res/source.json` y regenera la lista desde la raíz:

```sh
aidoku build sources/es.zonatmo/package.aix -o public -n zetazero
```

## Aviso

Proyecto sin relación con ZonaTMO ni con Aidoku. No aloja ni distribuye ningún contenido.

## Licencia

[MIT](LICENSE)
