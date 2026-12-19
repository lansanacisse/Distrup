class UrlSafety {
  static Uri? parse(String? raw) {
    final value = raw?.trim();
    if (value == null || value.isEmpty) return null;
    return Uri.tryParse(value);
  }

  static bool isWebUrl(String? raw) {
    final uri = parse(raw);
    return uri != null &&
        (uri.scheme == 'https' || uri.scheme == 'http') &&
        uri.host.isNotEmpty;
  }

  static bool isSecureImageUrl(String? raw) {
    final uri = parse(raw);
    return uri != null && uri.scheme == 'https' && uri.host.isNotEmpty;
  }
}
