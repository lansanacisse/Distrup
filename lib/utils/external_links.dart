import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
import 'url_safety.dart';

/// Ouvre un lien http(s) dans le navigateur externe. Tout autre schéma
/// (javascript:, intent:, file:…) est refusé. Affiche un message en cas
/// d'échec.
Future<void> openExternalUrl(BuildContext context, String? url) async {
  final messenger = ScaffoldMessenger.maybeOf(context);
  void showError(String text) =>
      messenger?.showSnackBar(SnackBar(content: Text(text)));

  final uri = UrlSafety.parse(url);
  if (uri == null || !UrlSafety.isWebUrl(url)) {
    showError('Lien invalide ou non sécurisé');
    return;
  }
  try {
    if (!await launchUrl(uri, mode: LaunchMode.externalApplication)) {
      showError("Impossible d'ouvrir ce lien");
    }
  } catch (_) {
    showError("Impossible d'ouvrir ce lien");
  }
}
