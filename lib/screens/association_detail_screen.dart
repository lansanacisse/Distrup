import 'package:flutter/material.dart';
import 'package:cached_network_image/cached_network_image.dart';
import 'package:url_launcher/url_launcher.dart';
import '../constants/theme.dart';
import '../models/association.dart';
import '../services/supabase_service.dart';
import '../services/storage_service.dart';

class AssociationDetailScreen extends StatefulWidget {
  final String id;
  const AssociationDetailScreen({super.key, required this.id});

  @override
  State<AssociationDetailScreen> createState() => _AssociationDetailScreenState();
}

class _AssociationDetailScreenState extends State<AssociationDetailScreen> {
  Association? _association;
  bool _loading  = true;
  bool _favorite = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final assoc = await SupabaseService.getAssociationById(widget.id);
    final fav   = await StorageService.isFavorite(widget.id);
    setState(() { _association = assoc; _favorite = fav; _loading = false; });
  }

  Future<void> _toggleFavorite() async {
    if (_favorite) {
      await StorageService.removeFavorite(widget.id);
    } else {
      await StorageService.addFavorite(widget.id);
    }
    setState(() => _favorite = !_favorite);
  }

  Future<void> _openUrl(String url) async {
    final uri = Uri.parse(url);
    if (await canLaunchUrl(uri)) launchUrl(uri, mode: LaunchMode.externalApplication);
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const Scaffold(
        backgroundColor: AppColors.cream,
        body: Center(child: CircularProgressIndicator(color: AppColors.terracotta)),
      );
    }
    if (_association == null) {
      return Scaffold(
        backgroundColor: AppColors.cream,
        appBar: AppBar(backgroundColor: AppColors.cream, elevation: 0),
        body: Center(
          child: Text('Association introuvable.',
              style: AppTextStyles.inter(color: AppColors.warmGray)),
        ),
      );
    }
    final a = _association!;
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: CustomScrollView(
        slivers: [
          // Hero image
          SliverAppBar(
            expandedHeight: 260,
            pinned: true,
            backgroundColor: AppColors.white,
            leading: GestureDetector(
              onTap: () => Navigator.pop(context),
              child: Container(
                margin: const EdgeInsets.all(8),
                decoration: BoxDecoration(
                  color: Colors.white.withOpacity(0.9),
                  shape: BoxShape.circle,
                ),
                child: const Icon(Icons.arrow_back, color: AppColors.darkGray),
              ),
            ),
            actions: [
              GestureDetector(
                onTap: _toggleFavorite,
                child: Container(
                  margin: const EdgeInsets.all(8),
                  width: 40,
                  height: 40,
                  decoration: BoxDecoration(
                    color: _favorite ? AppColors.terracotta : Colors.white.withOpacity(0.9),
                    shape: BoxShape.circle,
                  ),
                  child: Icon(
                    _favorite ? Icons.favorite : Icons.favorite_border,
                    color: _favorite ? AppColors.white : AppColors.darkGray,
                    size: 20,
                  ),
                ),
              ),
            ],
            flexibleSpace: FlexibleSpaceBar(
              background: a.image != null
                  ? CachedNetworkImage(
                      imageUrl: a.image!,
                      fit: BoxFit.cover,
                      placeholder: (_, __) => Container(color: AppColors.muted),
                      errorWidget: (_, __, ___) => Container(color: AppColors.muted),
                    )
                  : Container(color: AppColors.muted),
            ),
          ),

          // Contenu
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.fromLTRB(20, 20, 20, 40),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  // Titre
                  Text(a.name,
                      style: AppTextStyles.fraunces(size: 28, weight: FontWeight.w600)),
                  if (a.isVerified) ...[
                    const SizedBox(height: 4),
                    Text('✓ Association vérifiée FoodCampus',
                        style: AppTextStyles.inter(size: 12, color: AppColors.sage)),
                  ],
                  if (a.description != null) ...[
                    const SizedBox(height: 12),
                    Text(a.description!,
                        style: AppTextStyles.inter(
                            size: 15, color: AppColors.warmGray),
                    ),
                  ],

                  // Tags produits
                  if (a.products.isNotEmpty) ...[
                    const SizedBox(height: 12),
                    Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      children: a.products
                          .map((p) => Container(
                                padding: const EdgeInsets.symmetric(
                                    horizontal: 10, vertical: 5),
                                decoration: BoxDecoration(
                                  color: AppColors.muted,
                                  borderRadius: BorderRadius.circular(8),
                                ),
                                child: Text(p,
                                    style: AppTextStyles.inter(size: 12)),
                              ))
                          .toList(),
                    ),
                  ],
                  const SizedBox(height: 20),

                  // Adresse
                  _infoCard(
                    Icons.location_on_outlined,
                    'Adresse',
                    AppColors.sage,
                    [
                      a.address,
                      a.zipCode,
                      a.cityName,
                    ].where((e) => e != null && e.isNotEmpty).join(', '),
                  ),

                  // Horaires
                  _infoCard(
                    Icons.access_time,
                    'Horaires',
                    AppColors.sage,
                    [
                      a.freqLabel,
                      if (a.dayOfWeek != null) a.dayOfWeek!,
                      if (a.time != null) a.time!
                      else if (a.schedule != null) a.schedule!,
                    ].join(' · '),
                  ),

                  // Contact
                  if (a.phone != null || a.email != null || a.contact != null)
                    _contactCard(a),

                  // Capacité
                  if (a.capacity != null)
                    _infoCard(Icons.people_outline, 'Capacité',
                        AppColors.sage, '${a.capacity} personnes'),

                  // Conditions
                  if (a.requirements != null)
                    _infoCard(Icons.assignment_outlined, "Conditions d'accès",
                        AppColors.terracotta, a.requirements!),

                  const SizedBox(height: 24),

                  // Bouton s'inscrire
                  SizedBox(
                    width: double.infinity,
                    child: ElevatedButton(
                      onPressed: () {
                        if (a.registrationUrl != null) {
                          _openUrl(a.registrationUrl!);
                        } else {
                          ScaffoldMessenger.of(context).showSnackBar(
                            const SnackBar(
                                content: Text(
                                    "Aucun lien d'inscription disponible")),
                          );
                        }
                      },
                      style: ElevatedButton.styleFrom(
                        backgroundColor: AppColors.terracotta,
                        foregroundColor: AppColors.white,
                        padding:
                            const EdgeInsets.symmetric(vertical: 16),
                        shape: RoundedRectangleBorder(
                            borderRadius: BorderRadius.circular(14)),
                        elevation: 2,
                      ),
                      child: Text(
                        "S'inscrire à cette distribution",
                        style: AppTextStyles.inter(
                            size: 16,
                            weight: FontWeight.w500,
                            color: AppColors.white),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _infoCard(
      IconData icon, String title, Color iconBg, String value) {
    return Container(
      margin: const EdgeInsets.only(bottom: 10),
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: AppColors.white,
        borderRadius: BorderRadius.circular(14),
        border: Border.all(color: AppColors.border),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 40,
            height: 40,
            decoration: BoxDecoration(
                color: iconBg,
                borderRadius: BorderRadius.circular(10)),
            child: Icon(icon, color: AppColors.white, size: 20),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(title,
                    style: AppTextStyles.inter(
                        size: 13, weight: FontWeight.w600)),
                const SizedBox(height: 4),
                Text(value.trim(),
                    style: AppTextStyles.inter(
                        size: 14, color: AppColors.warmGray)),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _contactCard(Association a) {
    return Container(
      margin: const EdgeInsets.only(bottom: 10),
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: AppColors.white,
        borderRadius: BorderRadius.circular(14),
        border: Border.all(color: AppColors.border),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 40,
            height: 40,
            decoration: BoxDecoration(
                color: AppColors.sage,
                borderRadius: BorderRadius.circular(10)),
            child: const Icon(Icons.phone_outlined,
                color: AppColors.white, size: 20),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('Contact',
                    style: AppTextStyles.inter(
                        size: 13, weight: FontWeight.w600)),
                const SizedBox(height: 4),
                if (a.phone != null)
                  GestureDetector(
                    onTap: () => _openUrl('tel:${a.phone}'),
                    child: Text(a.phone!,
                        style: AppTextStyles.inter(
                            size: 14, color: AppColors.terracotta)),
                  ),
                if (a.email != null)
                  GestureDetector(
                    onTap: () => _openUrl('mailto:${a.email}'),
                    child: Text(a.email!,
                        style: AppTextStyles.inter(
                            size: 14, color: AppColors.terracotta)),
                  ),
                if (a.contact != null &&
                    a.phone == null &&
                    a.email == null)
                  Text(a.contact!,
                      style: AppTextStyles.inter(
                          size: 14, color: AppColors.warmGray)),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
