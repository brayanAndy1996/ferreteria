import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:movil_caja/aplicacion.dart';

/// Abre la aplicación sin cargar Rust: la versión del núcleo se entrega a mano.
Future<void> abrir(
  WidgetTester tester, {
  String version = '0.1.0',
  Size? pantalla,
  double escalaTexto = 1,
}) async {
  if (pantalla != null) {
    tester.view.devicePixelRatio = 1;
    tester.view.physicalSize = pantalla;
    addTearDown(tester.view.reset);
  }
  tester.platformDispatcher.textScaleFactorTestValue = escalaTexto;
  addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);

  await tester.pumpWidget(AplicacionFerreteria(versionNucleo: version));
  await tester.pumpAndSettle();
}

/// El texto entra completo a lo ancho y se puede llegar a él desplazando.
Future<void> seAlcanza(WidgetTester tester, String texto) async {
  final buscado = find.text(texto);
  await tester.ensureVisible(buscado);
  await tester.pumpAndSettle();

  final caja = tester.getRect(buscado);
  final pantalla = Offset.zero & (tester.view.physicalSize / tester.view.devicePixelRatio);
  expect(caja.left, greaterThanOrEqualTo(pantalla.left), reason: texto);
  expect(caja.right, lessThanOrEqualTo(pantalla.right), reason: texto);
  expect(caja.top, greaterThanOrEqualTo(pantalla.top), reason: texto);
  expect(caja.bottom, lessThanOrEqualTo(pantalla.bottom), reason: texto);
}

void main() {
  // Con la letra real las medidas son las del celular, no las de la letra de prueba.
  setUpAll(() async {
    final manrope = FontLoader('Manrope');
    for (final peso in ['400Regular', '600SemiBold']) {
      final bytes = File('fonts/Manrope_$peso.ttf').readAsBytesSync();
      manrope.addFont(Future.value(ByteData.sublistView(bytes)));
    }
    await manrope.load();
  });

  testWidgets('muestra «Ferretería» y la versión del núcleo que recibe', (tester) async {
    await abrir(tester, version: '9.8.7');

    expect(find.text('Ferretería'), findsOneWidget);
    expect(find.text('Núcleo 9.8.7'), findsOneWidget);
  });

  for (final escala in [1.0, 2.0]) {
    testWidgets('no se desborda en 320×568 con el texto a $escala', (tester) async {
      await abrir(tester, pantalla: const Size(320, 568), escalaTexto: escala);

      expect(tester.takeException(), isNull);
      await seAlcanza(tester, 'Ferretería');
      await seAlcanza(tester, 'Núcleo 0.1.0');
    });
  }

  testWidgets('el contraste del texto cumple la guía de accesibilidad', (tester) async {
    final semantica = tester.ensureSemantics();
    await abrir(tester);

    await expectLater(tester, meetsGuideline(textContrastGuideline));
    semantica.dispose();
  });
}
