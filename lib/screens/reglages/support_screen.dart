import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
import '../../constants/theme.dart';

class SupportScreen extends StatelessWidget {
  const SupportScreen({super.key});

  static const _paypalUrl = 'https://paypal.me/tandian7?locale.x=fr_FR&country.x=FR';
  static const _coffeeUrl = 'https://buymeacoffee.com/lansanacisse';

  Future<void> _openUrl(String url) async {
    final uri = Uri.parse(url);
    if (await canLaunchUrl(uri)) launchUrl(uri, mode: LaunchMode.externalApplication);
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: CustomScrollView(
        slivers: [
          SliverToBoxAdapter(
            child: Container(
              width: double.infinity,
              color: AppColors.cream,
              padding: const EdgeInsets.fromLTRB(20, 56, 20, 22),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  GestureDetector(
                    onTap: () => Navigator.pop(context),
                    child: Container(
                      width: 36, height: 36,
                      margin: const EdgeInsets.only(bottom: 20),
                      decoration: BoxDecoration(
                        color:        Colors.white.withOpacity(0.2),
                        borderRadius: BorderRadius.circular(10),
                      ),
                      child: const Icon(Icons.arrow_back,
                          color: Colors.white, size: 18),
                    ),
                  ),
                  Text('Soutenez FoodCampus',
                      style: AppTextStyles.inter(
                          size: 22, weight: FontWeight.w700,
                          color: AppColors.darkGray)),
                  const SizedBox(height: 16),
                  Row(
                    children: [
                      Container(
                        width: 44, height: 44,
                        decoration: BoxDecoration(
                          color:  Colors.white.withOpacity(0.15),
                          shape:  BoxShape.circle,
                          border: Border.all(
                              color: Colors.white.withOpacity(0.3), width: 2),
                        ),
                        child: const Center(
                            child: Text('👤', style: TextStyle(fontSize: 20))),
                      ),
                      const SizedBox(width: 12),
                      Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text('Lansana',
                              style: AppTextStyles.inter(
                                  size: 14, weight: FontWeight.w700,
                                  color: AppColors.darkGray)),
                          Text('Créateur de FoodCampus',
                              style: AppTextStyles.inter(
                                  size: 12,
                                  color: AppColors.darkGray.withOpacity(0.7))),
                        ],
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ),

          // ── Description sur fond crème ────────────────────────────────────
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.fromLTRB(20, 20, 20, 0),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    "Quand je suis arrivé en France pour mes études, j'ai connu la "
                    "précarité de près avec des fins de mois difficiles, des repas sautés, "
                    "sans savoir vers qui se tourner.",
                    style: AppTextStyles.inter(size: 13, color: AppColors.warmGray),
                  ),
                  const SizedBox(height: 8),
                  Text(
                    "Aujourd'hui data scientist et développeur, j'ai créé FoodCampus "
                    "pour que plus aucun étudiant ne soit dans cette situation. "
                    "Je le développe seul, sur mon temps libre.",
                    style: AppTextStyles.inter(size: 13, color: AppColors.warmGray),
                  ),
                ],
              ),
            ),
          ),

          // ── Pourquoi nous soutenir ────────────────────────────────────────
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.fromLTRB(20, 24, 20, 0),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const _SectionLabel(label: 'Pourquoi nous soutenir'),
                  const _ValueRow(
                    emoji: '🕊️',
                    title: '100% gratuit',
                    desc:  'Sans abonnement ni frais cachés, pour toujours.',
                  ),
                  const _ValueRow(
                    emoji: '🤝',
                    title: 'Open source',
                    desc:  'Code ouvert et accessible à tous sur GitHub.',
                  ),
                  const _ValueRow(
                    emoji: '🚫',
                    title: 'Sans publicité',
                    desc:  'Aucune pub, aucun tracking, aucun partenaire.',
                  ),
                  const _ValueRow(
                    emoji: '🔄',
                    title: 'Mises à jour régulières',
                    desc:  'Nouvelles villes et associations ajoutées en continu.',
                  ),
                  const _ValueRow(
                    emoji: '🔒',
                    title: 'Confidentialité respectée',
                    desc:  'Zéro donnée personnelle collectée.',
                  ),
                ],
              ),
            ),
          ),

          // ── Faire un don ──────────────────────────────────────────────────
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.fromLTRB(20, 24, 20, 48),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const _SectionLabel(label: 'Faire un don'),
                  Text(
                    "100% des dons vont au développement et à l'hébergement.",
                    style: AppTextStyles.inter(size: 12, color: AppColors.warmGray),
                  ),
                  const SizedBox(height: 12),
                  _DonButton(
                    emoji:      '💙',
                    label:      'Soutenir via PayPal',
                    desc:       'Paiement sécurisé',
                    background: AppColors.sage,
                    onTap:      () => _openUrl(_paypalUrl),
                  ),
                  const SizedBox(height: 10),
                  _DonButton(
                    emoji:      '☕',
                    label:      'Offrir un café',
                    desc:       'Via Buy Me a Coffee',
                    background: AppColors.terracottaDark,
                    onTap:      () => _openUrl(_coffeeUrl),
                  ),
                  const SizedBox(height: 28),
                  Center(
                    child: Text('Merci pour votre soutien 🙏',
                        style: AppTextStyles.inter(
                            size: 13, color: AppColors.warmGray)),
                  ),
                ],
              ),
            ),
          ),

        ],
      ),
    );
  }
}

// ── Sub-widgets ───────────────────────────────────────────────────────────────

class _SectionLabel extends StatelessWidget {
  final String label;
  const _SectionLabel({required this.label});

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 10),
      child: Text(label.toUpperCase(),
          style: AppTextStyles.inter(
              size: 11, weight: FontWeight.w700, color: AppColors.warmGray)),
    );
  }
}

class _ValueRow extends StatelessWidget {
  final String emoji;
  final String title;
  final String desc;
  const _ValueRow({
    required this.emoji,
    required this.title,
    required this.desc,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: const EdgeInsets.only(bottom: 8),
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 11),
      decoration: BoxDecoration(
        color:        AppColors.white,
        borderRadius: BorderRadius.circular(12),
        border:       Border.all(color: AppColors.border),
      ),
      child: Row(
        children: [
          Container(
            width: 34, height: 34,
            decoration: BoxDecoration(
              color:        AppColors.sage.withOpacity(0.10),
              borderRadius: BorderRadius.circular(9),
            ),
            child: Center(
              child: Text(emoji, style: const TextStyle(fontSize: 16)),
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(title,
                    style: AppTextStyles.inter(
                        size: 13, weight: FontWeight.w600)),
                const SizedBox(height: 1),
                Text(desc,
                    style: AppTextStyles.inter(
                        size: 12, color: AppColors.warmGray)),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _DonButton extends StatelessWidget {
  final String       emoji;
  final String       label;
  final String       desc;
  final Color        background;
  final VoidCallback onTap;
  const _DonButton({
    required this.emoji,
    required this.label,
    required this.desc,
    required this.background,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: onTap,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
        decoration: BoxDecoration(
          color:        background,
          borderRadius: BorderRadius.circular(14),
        ),
        child: Row(
          children: [
            Container(
              width: 40, height: 40,
              decoration: BoxDecoration(
                color:        Colors.white.withOpacity(0.15),
                borderRadius: BorderRadius.circular(10),
              ),
              child: Center(
                child: Text(emoji, style: const TextStyle(fontSize: 20)),
              ),
            ),
            const SizedBox(width: 14),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(label,
                      style: AppTextStyles.inter(
                          size: 14, weight: FontWeight.w600,
                          color: AppColors.white)),
                  const SizedBox(height: 2),
                  Text(desc,
                      style: AppTextStyles.inter(
                          size: 12,
                          color: AppColors.white.withOpacity(0.6))),
                ],
              ),
            ),
            Icon(Icons.arrow_forward_ios,
                color: AppColors.white.withOpacity(0.4), size: 14),
          ],
        ),
      ),
    );
  }
}