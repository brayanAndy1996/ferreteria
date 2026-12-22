import 'package:material_ui/material_ui.dart';

import 'pantallas/inicio.dart';
import 'tema/tema.dart';

class AplicacionFerreteria extends StatelessWidget {
  const AplicacionFerreteria({super.key, required this.versionNucleo});

  final String versionNucleo;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Ferretería',
      debugShowCheckedModeBanner: false,
      theme: temaFerreteria,
      home: PantallaInicio(versionNucleo: versionNucleo),
    );
  }
}
