import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
import '../../constants/theme.dart';
import '../../services/storage_service.dart';
import '../city_selector_screen.dart';
import 'support_screen.dart';


class ReglagesScreen extends StatefulWidget {
  const ReglagesScreen({super.key});

  @override
  State<ReglagesScreen> createState() => _ReglagesScreenState();
}

class _ReglagesScreenState extends State<ReglagesScreen> {
  Map<String, String>? _city;

  @override
  void initState() {
    super.initState();
    _loadCity();
  }

  Future<void> _loadCity() async {
    final city = await StorageService.getSavedCity();
    if (!mounted) return;
    setState(() => _city = city);
  }

  Future<void> _changeCity() async {
    final selected = await Navigator.push<Map<String, String>>(
      context,
      MaterialPageRoute(builder: (_) => CitySelectorScreen(current: _city)),
    );
    if (selected == null) return;
    await StorageService.saveCity(selected);
    setState(() => _city = selected);
  }

  Future<void> _openInApp(String url) async {
    final uri = Uri.parse(url);
    if (await canLaunchUrl(uri)) launchUrl(uri, mode: LaunchMode.inAppWebView);
  }

  Future<void> _openExternal(String url) async {
    final uri = Uri.parse(url);
    if (await canLaunchUrl(uri)) launchUrl(uri, mode: LaunchMode.externalApplication);
  }

  void _pushScreen(Widget screen) => Navigator.push(
      context, MaterialPageRoute(builder: (_) => screen));

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(20, 28, 20, 48),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Réglages',
                  style: AppTextStyles.inter(size: 28, weight: FontWeight.w700)),
              const SizedBox(height: 28),

              // ── Localisation ──
              const _SectionLabel(label: 'Localisation'),
              _SettingsTile(
                icon:  Icons.location_on_outlined,
                label: 'Ville actuelle',
                trailing: _city != null
                    ? Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Text(_city!['name']!,
                              style: AppTextStyles.inter(
                                  size: 14, color: AppColors.warmGray)),
                          const SizedBox(width: 4),
                          const Icon(Icons.chevron_right,
                              color: AppColors.warmGray, size: 20),
                        ],
                      )
                    : null,
                onTap: _changeCity,
              ),

              const SizedBox(height: 24),

              // ── Support ──
              const _SectionLabel(label: 'Support'),
              _SettingsTile(
                icon:  Icons.help_outline,
                label: 'Aide et FAQ',
                onTap: () => _openExternal('https://lansanacisse.github.io/foodcampus/faq'),
              ),
              _SettingsTile(
                icon:  Icons.lock_outline,
                label: 'Confidentialité',
                onTap: () => _openExternal('https://lansanacisse.github.io/foodcampus/confidentialite'),
              ),
              _SettingsTile(
                icon:  Icons.star_outline,
                label: "Noter l'application",
                onTap: () => _openExternal(
                  Theme.of(context).platform == TargetPlatform.iOS
                      ? 'https://apps.apple.com/app/foodcampus/idXXXXXXXXXX'
                      : 'https://play.google.com/store/apps/details?id=com.foodcampus.app',
                ),
              ),

              const SizedBox(height: 24),

              // ── Projet ──
              const _SectionLabel(label: 'Projet'),
              _SettingsTile(
                icon:  Icons.code,
                label: 'Code source',
                onTap: () => _openExternal('https://github.com/lansanacisse/foodcampus'),
              ),
              _SettingsTile(
                icon:      Icons.favorite_outline,
                label:     'Nous soutenir',
                iconColor: AppColors.terracotta,
                onTap:     () => _pushScreen(const SupportScreen()),
              ),

              const SizedBox(height: 32),
              Center(
                child: Text('FoodCampus v2.0.0',
                    style: AppTextStyles.inter(size: 12, color: AppColors.warmGray)),
              ),
            ],
          ),
        ),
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
      padding: const EdgeInsets.only(bottom: 8),
      child: Text(label.toUpperCase(),
          style: AppTextStyles.inter(
              size: 11, weight: FontWeight.w600, color: AppColors.warmGray)),
    );
  }
}

class _SettingsTile extends StatelessWidget {
  final IconData     icon;
  final String       label;
  final Color        iconColor;
  final Widget?      trailing;
  final VoidCallback onTap;

  const _SettingsTile({
    required this.icon,
    required this.label,
    required this.onTap,
    this.iconColor = AppColors.sage,
    this.trailing,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: const EdgeInsets.only(bottom: 8),
      decoration: BoxDecoration(
        color:        AppColors.white,
        borderRadius: BorderRadius.circular(14),
        border:       Border.all(color: AppColors.border),
      ),
      child: ListTile(
        onTap:  onTap,
        shape:  RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
        leading: Container(
          width: 36, height: 36,
          decoration: BoxDecoration(
            color:        iconColor.withOpacity(0.12),
            borderRadius: BorderRadius.circular(10),
          ),
          child: Icon(icon, color: iconColor, size: 20),
        ),
        title: Text(label,
            style: AppTextStyles.inter(size: 15, weight: FontWeight.w500)),
        trailing: trailing ??
            const Icon(Icons.chevron_right, color: AppColors.warmGray, size: 20),
      ),
    );
  }
}
