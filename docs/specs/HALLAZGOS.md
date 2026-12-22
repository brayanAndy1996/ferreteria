# Hallazgos

| Spec | Hallazgo | Severidad | Causa raíz | Estación | Cambio en la fábrica (commit) |
| --- | --- | --- | --- | --- | --- |
| 001 | La web pedía al cajero revisar que el servidor esté encendido, algo que no puede hacer | baja | Spec ambigua: no fijaba los textos de error | arquitecto | Texto corregido; la regla ya está en `CLAUDE.md`: decir qué pasó y qué puede hacer |
| 001 | En un celular de 320 px con letra al doble, un título se parte a mitad de palabra | baja | Prueba débil: solo miraba desbordes | tester | Se comprueba en las pantallas reales (spec 013); la actual es provisional |
| 001 | `rusqlite` 0.44 y `sqlx` 0.9.1 no pueden convivir en el proyecto | media | Falta en el plan: versiones revisadas por separado | arquitecto | Se compila la combinación completa antes de aprobar versiones; anotado en `docs/03-arquitectura.md`, sección 7 |
