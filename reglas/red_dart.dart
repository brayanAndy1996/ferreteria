// ruleid: red-desde-dart-importacion
import 'package:http/http.dart' as http;
// ruleid: red-desde-dart-importacion
import 'package:dio/dio.dart';
// ok: red-desde-dart-importacion
import 'package:material_ui/material_ui.dart';

void mala() {
  // ruleid: red-desde-dart
  final cliente = HttpClient();
  // ruleid: red-desde-dart
  final otro = new HttpClient();
  // ruleid: red-desde-dart
  final canal = WebSocket.connect('ws://ejemplo');
}

void buena() {
  // ok: red-desde-dart
  final version = versionNucleo();
}
