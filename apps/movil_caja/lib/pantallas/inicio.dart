import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../tema/tema.dart';

/// Pantalla de inicio. Recibe la versión ya resuelta, así se prueba sin cargar Rust.
class PantallaInicio extends StatelessWidget {
  const PantallaInicio({super.key, required this.versionNucleo});

  final String versionNucleo;

  @override
  Widget build(BuildContext context) {
    return AnnotatedRegion<SystemUiOverlayStyle>(
      value: SystemUiOverlayStyle.dark,
      child: Scaffold(
        body: DecoratedBox(
          decoration: const BoxDecoration(
            gradient: LinearGradient(
              begin: Alignment.topCenter,
              end: Alignment.bottomCenter,
              colors: [Colores.fondoArriba, Colores.fondoAbajo],
            ),
          ),
          child: Stack(
            fit: StackFit.expand,
            children: [
              const _Luz(),
              SafeArea(
                child: Center(
                  child: SingleChildScrollView(
                    padding: const EdgeInsets.all(Medidas.margen),
                    child: _Tarjeta(versionNucleo: versionNucleo),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// Brillo de la esquina superior derecha.
class _Luz extends StatelessWidget {
  const _Luz();

  @override
  Widget build(BuildContext context) {
    return const Positioned(
      top: -Medidas.radioLuz / 2,
      right: -Medidas.radioLuz / 2,
      width: Medidas.radioLuz,
      height: Medidas.radioLuz,
      child: IgnorePointer(
        child: DecoratedBox(
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            gradient: RadialGradient(colors: [Colores.luz, Color(0x00FFE48C)]),
          ),
        ),
      ),
    );
  }
}

class _Tarjeta extends StatelessWidget {
  const _Tarjeta({required this.versionNucleo});

  final String versionNucleo;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.all(Medidas.relleno),
      decoration: BoxDecoration(
        color: Colores.arena,
        borderRadius: BorderRadius.circular(Radios.tarjeta),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          const Text('Ferretería', style: Letras.tituloInicio),
          const SizedBox(height: Medidas.separacion),
          Container(
            constraints: const BoxConstraints(minHeight: Medidas.altoPildora),
            padding: const EdgeInsets.symmetric(horizontal: Medidas.relleno),
            decoration: BoxDecoration(
              color: Colores.amarillo,
              borderRadius: BorderRadius.circular(Radios.pildora),
            ),
            child: Center(
              widthFactor: 1,
              heightFactor: 1,
              child: Text('Núcleo $versionNucleo', style: Letras.pildora),
            ),
          ),
        ],
      ),
    );
  }
}
