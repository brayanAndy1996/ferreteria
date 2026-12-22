import 'package:material_ui/material_ui.dart';

import 'aplicacion.dart';
import 'src/rust/api/nucleo.dart';
import 'src/rust/frb_generated.dart';

Future<void> main() async {
  await RustLib.init();
  runApp(AplicacionFerreteria(versionNucleo: version()));
}
