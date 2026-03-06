import 'package:flutter/material.dart';
import 'package:cached_network_image/cached_network_image.dart';
import 'package:url_launcher/url_launcher.dart';
import '../constants/theme.dart';

class DonationPoint {
  final String id;
  final String name;
  final String address;
  final String city;
  final List<String> accepts;
  final String schedule;
  final String image;
  final bool open;

  const DonationPoint({
    required this.id,
    required this.name,
    required this.address,
    required this.city,
    required this.accepts,
    required this.schedule,
    required this.image,
    required this.open,
  });
}

const _points = [
  DonationPoint(
    id: '1',
    name: 'Point de collecte - Cité U Kellermann',
    address: '17 boulevard Kellermann',
    city: 'Paris 13e',
    accepts: ['Produits secs', 'Conserves', 'Pâtes', 'Riz', 'Huile'],
    schedule: 'Lun-Ven : 9h-18h',
    image: 'https://images.unsplash.com/photo-1696066765979-dc0856860714?w=600&q=80',
    open: true,
  ),
  DonationPoint(
    id: '2',
    name: 'Collecte Campus - Jussieu',
    address: '4 place Jussieu',
    city: 'Paris 5e',
    accepts: ['Fruits', 'Légumes', 'Produits d\'hygiène', 'Produits bébé'],
    schedule: 'Mar-Sam : 10h-17h',
    image: 'https://images.unsplash.com/photo-1748342319942-223b99937d4e?w=600&q=80',
    open: true,
  ),
  DonationPoint(
    id: '3',
    name: 'Dépôt Solidaire - Censier',
    address: '13 rue Santeuil',
    city: 'Paris 5e',
    accepts: ['Vêtements', 'Livres', 'Fournitures scolaires'],
    schedule: 'Lun-Jeu : 14h-19h',
    image: 'https://images.unsplash.com/photo-1738618141224-815f18b8e469?w=600&q=80',
    open: false,
  ),
  DonationPoint(
    id: '4',
    name: 'Centre de collecte - Tolbiac',
    address: '17 rue de Tolbiac',
    city: 'Paris 13e',
    accepts: ['Produits secs', 'Conserves', 'Boissons', 'Snacks'],
    schedule: 'Mer-Ven : 12h-16h',
    image: 'https://images.unsplash.com/photo-1769837230054-7f3a7356dde1?w=600&q=80',
    open: true,
  ),
];

class DonationsScreen extends StatefulWidget {
  const DonationsScreen({super.key});

  @override
  State<DonationsScreen> createState() => _DonationsScreenState();
}

class _DonationsScreenState extends State<DonationsScreen> {
  String? _expandedId;

  Future<void> _openMaps(DonationPoint p) async {
    final query = Uri.encodeComponent('${p.address}, ${p.city}');
    final uri = Uri.parse('https://maps.google.com/?q=$query');
    if (await canLaunchUrl(uri)) launchUrl(uri, mode: LaunchMode.externalApplication);
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: SafeArea(
        child: CustomScrollView(
          slivers: [
            // Header
            SliverToBoxAdapter(
              child: Padding(
                padding: const EdgeInsets.fromLTRB(20, 24, 20, 16),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Points de collecte',
                        style: AppTextStyles.fraunces(size: 28, weight: FontWeight.w600)),
                    const SizedBox(height: 4),
                    Text('Donnez ce que vous pouvez, quand vous le pouvez',
                        style: AppTextStyles.inter(size: 14, color: AppColors.warmGray)),
                  ],
                ),
              ),
            ),

            // Bannière info
            SliverToBoxAdapter(
              child: Container(
                margin: const EdgeInsets.fromLTRB(16, 0, 16, 16),
                padding: const EdgeInsets.all(16),
                decoration: BoxDecoration(
                  color: AppColors.terracotta,
                  borderRadius: BorderRadius.circular(16),
                ),
                child: Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Text('📦', style: TextStyle(fontSize: 24)),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text('Comment donner ?',
                              style: AppTextStyles.inter(
                                  size: 15, weight: FontWeight.w600, color: AppColors.white)),
                          const SizedBox(height: 4),
                          Text(
                            'Déposez vos dons dans l\'un de nos points de collecte. '
                            'Tous les produits non périssables et en bon état sont acceptés !',
                            style: AppTextStyles.inter(
                                size: 13, color: AppColors.white.withOpacity(0.9)),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),

            // Liste des points
            SliverList(
              delegate: SliverChildBuilderDelegate(
                (_, i) => _DonationCard(
                  point: _points[i],
                  expanded: _expandedId == _points[i].id,
                  onTap: () => setState(() =>
                      _expandedId = _expandedId == _points[i].id ? null : _points[i].id),
                  onConfirm: () {
                    ScaffoldMessenger.of(context).showSnackBar(
                      SnackBar(
                        content: Text('Don confirmé à : ${_points[i].name} 🎉'),
                        backgroundColor: AppColors.sage,
                      ),
                    );
                    setState(() => _expandedId = null);
                  },
                  onItinerary: () => _openMaps(_points[i]),
                ),
                childCount: _points.length,
              ),
            ),

            // Stats footer
            SliverToBoxAdapter(
              child: Container(
                margin: const EdgeInsets.fromLTRB(16, 8, 16, 32),
                padding: const EdgeInsets.all(20),
                decoration: BoxDecoration(
                  color: AppColors.white,
                  borderRadius: BorderRadius.circular(16),
                  border: Border.all(color: AppColors.border),
                ),
                child: Column(
                  children: [
                    const Text('👥', style: TextStyle(fontSize: 28)),
                    const SizedBox(height: 4),
                    Text('Cette semaine',
                        style: AppTextStyles.inter(size: 13, color: AppColors.warmGray)),
                    Text('247 étudiants aidés',
                        style: AppTextStyles.fraunces(
                            size: 24, weight: FontWeight.w600, color: AppColors.terracotta)),
                    Text('grâce à vos dons 💚',
                        style: AppTextStyles.inter(size: 13, color: AppColors.warmGray)),
                  ],
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _DonationCard extends StatelessWidget {
  final DonationPoint point;
  final bool expanded;
  final VoidCallback onTap;
  final VoidCallback onConfirm;
  final VoidCallback onItinerary;

  const _DonationCard({
    required this.point,
    required this.expanded,
    required this.onTap,
    required this.onConfirm,
    required this.onItinerary,
  });

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: onTap,
      child: Container(
        margin: const EdgeInsets.fromLTRB(16, 0, 16, 12),
        decoration: BoxDecoration(
          color: AppColors.white,
          borderRadius: BorderRadius.circular(20),
          border: Border.all(color: AppColors.border),
          boxShadow: const [
            BoxShadow(color: Color(0x10000000), blurRadius: 8, offset: Offset(0, 2)),
          ],
        ),
        clipBehavior: Clip.hardEdge,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // Image
            SizedBox(
              height: 128,
              child: Stack(
                children: [
                  Positioned.fill(
                    child: CachedNetworkImage(
                      imageUrl: point.image,
                      fit: BoxFit.cover,
                      placeholder: (_, __) => Container(color: AppColors.muted),
                      errorWidget: (_, __, ___) => Container(color: AppColors.muted),
                    ),
                  ),
                  Positioned(
                    top: 10,
                    right: 10,
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                      decoration: BoxDecoration(
                        color: point.open
                            ? AppColors.sage.withOpacity(0.9)
                            : AppColors.warmGray.withOpacity(0.9),
                        borderRadius: BorderRadius.circular(99),
                      ),
                      child: Text(
                        point.open ? 'Ouvert' : 'Fermé',
                        style: AppTextStyles.inter(
                            size: 11, weight: FontWeight.w500, color: AppColors.white),
                      ),
                    ),
                  ),
                ],
              ),
            ),

            // Contenu
            Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(point.name,
                      style: AppTextStyles.fraunces(size: 17, weight: FontWeight.w600)),
                  const SizedBox(height: 6),
                  _row(Icons.location_on_outlined, '${point.address}, ${point.city}'),
                  const SizedBox(height: 4),
                  _row(Icons.calendar_today_outlined, point.schedule),
                  const SizedBox(height: 10),
                  Text('Produits acceptés :',
                      style: AppTextStyles.inter(size: 12, color: AppColors.warmGray)),
                  const SizedBox(height: 6),
                  Wrap(
                    spacing: 6,
                    runSpacing: 4,
                    children: (expanded ? point.accepts : point.accepts.take(3).toList())
                        .map((a) => _tag(a))
                        .toList()
                      ..addAll(
                        !expanded && point.accepts.length > 3
                            ? [_tag('+${point.accepts.length - 3}', muted: true)]
                            : [],
                      ),
                  ),

                  // Actions dépliées
                  if (expanded) ...[
                    const SizedBox(height: 14),
                    Divider(color: AppColors.border),
                    const SizedBox(height: 10),
                    SizedBox(
                      width: double.infinity,
                      child: ElevatedButton.icon(
                        onPressed: onConfirm,
                        icon: const Icon(Icons.check_circle_outline, size: 18),
                        label: const Text('Confirmer mon don'),
                        style: ElevatedButton.styleFrom(
                          backgroundColor: AppColors.terracotta,
                          foregroundColor: AppColors.white,
                          padding: const EdgeInsets.symmetric(vertical: 12),
                          shape: RoundedRectangleBorder(
                              borderRadius: BorderRadius.circular(12)),
                        ),
                      ),
                    ),
                    const SizedBox(height: 8),
                    SizedBox(
                      width: double.infinity,
                      child: OutlinedButton(
                        onPressed: onItinerary,
                        style: OutlinedButton.styleFrom(
                          foregroundColor: AppColors.darkGray,
                          padding: const EdgeInsets.symmetric(vertical: 10),
                          side: BorderSide(color: AppColors.border),
                          shape: RoundedRectangleBorder(
                              borderRadius: BorderRadius.circular(12)),
                        ),
                        child: Text('Obtenir l\'itinéraire',
                            style: AppTextStyles.inter(size: 13)),
                      ),
                    ),
                  ],
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _row(IconData icon, String text) => Row(
        children: [
          Icon(icon, size: 14, color: AppColors.sage),
          const SizedBox(width: 6),
          Expanded(
            child: Text(text,
                style: AppTextStyles.inter(size: 13, color: AppColors.darkGray),
                maxLines: 1,
                overflow: TextOverflow.ellipsis),
          ),
        ],
      );

  Widget _tag(String label, {bool muted = false}) => Container(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
        decoration: BoxDecoration(
          color: AppColors.muted,
          borderRadius: BorderRadius.circular(6),
        ),
        child: Text(label,
            style: AppTextStyles.inter(
                size: 11, color: muted ? AppColors.warmGray : AppColors.darkGray)),
      );
}
