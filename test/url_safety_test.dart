import 'package:flutter_test/flutter_test.dart';
import 'package:foodcampus/utils/url_safety.dart';

void main() {
  group('UrlSafety.isWebUrl', () {
    test('accepte http et https avec un hôte', () {
      expect(UrlSafety.isWebUrl('https://example.org'), isTrue);
      expect(UrlSafety.isWebUrl('http://example.org/page'), isTrue);
      expect(UrlSafety.isWebUrl('  https://example.org  '), isTrue);
    });

    test('rejette les schémas dangereux ou absents', () {
      expect(UrlSafety.isWebUrl('javascript:alert(1)'), isFalse);
      expect(UrlSafety.isWebUrl('file:///etc/passwd'), isFalse);
      expect(UrlSafety.isWebUrl('intent://scan#Intent;end'), isFalse);
      expect(UrlSafety.isWebUrl('example.org'), isFalse);
      expect(UrlSafety.isWebUrl('https://'), isFalse);
    });

    test('rejette null et vide', () {
      expect(UrlSafety.isWebUrl(null), isFalse);
      expect(UrlSafety.isWebUrl(''), isFalse);
      expect(UrlSafety.isWebUrl('   '), isFalse);
    });
  });

  group('UrlSafety.isSecureImageUrl', () {
    test("n'accepte que https", () {
      expect(UrlSafety.isSecureImageUrl('https://cdn.example.org/a.png'), isTrue);
      expect(UrlSafety.isSecureImageUrl('http://cdn.example.org/a.png'), isFalse);
      expect(UrlSafety.isSecureImageUrl('data:image/png;base64,AAAA'), isFalse);
      expect(UrlSafety.isSecureImageUrl(null), isFalse);
    });
  });
}
