# 0002 · Dinero, costos y cantidades

Estado: **propuesto** · 2026-12-22

## Contexto

El mismo monto pasa por Rust, PostgreSQL, SQLite, JSON, TypeScript y Dart. Cada conversión es una ocasión de perder un céntimo (RN-01, RN-03, RN-07).

## Opciones

| Opción | A favor | En contra |
| --- | --- | --- |
| **A. Enteros en la unidad mínima** | Idénticos en los seis lugares; exactos; sin librerías | En SQL a mano hay que dividir entre 100 |
| B. Decimales (`rust_decimal` y `NUMERIC`), texto en JSON | Se leen directo | SQLite no tiene decimales; TypeScript y Dart necesitan otra librería o convierten a flotante |
| C. Flotantes | — | Prohibido por RN-01 |

## Decisión

Opción A. Todo es un entero de 64 bits: `bigint` en PostgreSQL, `INTEGER` en SQLite, número entero en JSON, `number` en TypeScript e `int` en Dart.

| Dato | Tipo en `dominio` | Unidad | Campo |
| --- | --- | --- | --- |
| Monto | `Soles` | céntimos | `total_centimos` |
| Cantidad y equivalencia | `Cantidad` | milésimas | `cantidad_milesimas` |
| Costo por unidad base | `CostoUnitario` | millonésimas de sol | `costo_millonesimas` |
| Tasa y porcentaje | `Tasa` | centésimas de punto: 1800 = 18 % | `tasa_centesimas` |

- Solo `dominio` opera. Multiplica en 128 bits y redondea con medio hacia arriba. Mezclar tipos no compila.
- Los clientes reciben los montos ya calculados y solo les dan formato, con una única función.
- Excepción: Excel entrega flotantes. Se convierten en un solo punto, que rechaza lo que tenga más decimales de los permitidos.

## Consecuencias

- Los casos CO-01 a CO-05, CO-07 y CO-09 son pruebas de `dominio`; CO-06, CO-08 y CO-10 necesitan la base.
- No se usa `rust_decimal`.
- Los valores unitarios con más decimales que pide SUNAT se calcularán al emitir, en la versión 2.
