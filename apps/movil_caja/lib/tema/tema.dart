/// Colores, radios y medidas del estilo aprobado (docs/diseno/estilo.md).
library;

import 'package:material_ui/material_ui.dart';

abstract final class Colores {
  static const amarillo = Color(0xFFFFCB2E);
  static const tinta = Color(0xFF14161B);
  static const luz = Color(0xFFFFE48C);
  static const fondoArriba = Color(0xFFFFF5D2);
  static const fondoAbajo = Color(0xFFFFFFFF);
  static const arena = Color(0xFFFBF3D9);
  static const gris = Color(0xFF5C584C);
}

abstract final class Radios {
  static const tarjeta = 24.0;
  static const pildora = 999.0;
}

abstract final class Medidas {
  static const margen = 20.0;
  static const relleno = 24.0;
  static const separacion = 16.0;
  static const altoPildora = 48.0;
  static const radioLuz = 280.0;
}

abstract final class Letras {
  static const familia = 'Manrope';

  static const tituloInicio = TextStyle(
    fontSize: 34,
    fontWeight: FontWeight.w400,
    color: Colores.tinta,
  );

  static const pildora = TextStyle(
    fontSize: 14,
    fontWeight: FontWeight.w600,
    color: Colores.tinta,
    fontFeatures: [FontFeature.tabularFigures()],
  );
}

final ThemeData temaFerreteria = ThemeData(
  fontFamily: Letras.familia,
  colorScheme: ColorScheme.fromSeed(
    seedColor: Colores.amarillo,
    primary: Colores.amarillo,
    onPrimary: Colores.tinta,
    surface: Colores.fondoAbajo,
    onSurface: Colores.tinta,
  ),
);
