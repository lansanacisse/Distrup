import 'package:flutter/material.dart';
import '../../constants/theme.dart';
import '../../utils/external_links.dart';

class SupportScreen extends StatefulWidget {
  const SupportScreen({super.key});

  @override
  State<SupportScreen> createState() => _SupportScreenState();
}

class _SupportScreenState extends State<SupportScreen> {
  static const _paypalUrl =
      'https://paypal.me/tandian7?locale.x=fr_FR&country.x=FR';

  Future<void> _openUrl(String url) => openExternalUrl(context, url);

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      appBar: AppBar(
        backgroundColor: AppColors.cream,
        elevation: 0,
        leading: IconButton(
          icon: const Icon(Icons.arrow_back, color: AppColors.darkGray),
          onPressed: () => Navigator.pop(context),
        ),
      ),
      body: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(24, 8, 24, 40),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Soutenir foodCampus',
              style: AppTextStyles.fraunces(size: 30, weight: FontWeight.w700),
            ),
            const SizedBox(height: 12),
            Text(
              "Votre soutien aide à faire vivre un projet gratuit, indépendant et utile aux étudiants. J'ai créé foodCampus parce que je sais ce que représente la précarité étudiante et le fait de ne pas savoir vers qui se tourner. Les dons servent uniquement au développement, à la maintenance et à l'hébergement de l'application.",
              style: AppTextStyles.inter(size: 15, color: AppColors.warmGray),
            ),
            const SizedBox(height: 20),
            Container(
              width: double.infinity,
              padding: const EdgeInsets.all(20),
              decoration: BoxDecoration(
                color: AppColors.darkGray,
                borderRadius: BorderRadius.circular(24),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Un geste simple pour soutenir le projet.',
                    style: AppTextStyles.inter(
                      size: 15,
                      weight: FontWeight.w600,
                      color: AppColors.white,
                    ),
                  ),
                  const SizedBox(height: 16),
                  SizedBox(
                    width: double.infinity,
                    child: ElevatedButton(
                      onPressed: () => _openUrl(_paypalUrl),
                      style: ElevatedButton.styleFrom(
                        backgroundColor: AppColors.sage,
                        foregroundColor: AppColors.white,
                        padding: const EdgeInsets.symmetric(vertical: 16),
                        shape: RoundedRectangleBorder(
                          borderRadius: BorderRadius.circular(16),
                        ),
                        elevation: 0,
                      ),
                      child: Text(
                        'Soutenir via PayPal',
                        style: AppTextStyles.inter(
                          size: 15,
                          weight: FontWeight.w600,
                          color: AppColors.white,
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
