import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import '../constants/theme.dart';
import '../constants/cities.dart';
import '../services/storage_service.dart';
import '../services/supabase_service.dart';
import '../widgets/app_logo.dart';

class OnboardingScreen extends StatefulWidget {
  const OnboardingScreen({super.key});

  @override
  State<OnboardingScreen> createState() => _OnboardingScreenState();
}

class _OnboardingScreenState extends State<OnboardingScreen>
    with SingleTickerProviderStateMixin {
  Map<String, String>? _selectedCity;
  List<Map<String, dynamic>> _cities = [];
  bool _loading = true;
  late AnimationController _ctrl;
  late Animation<double> _fadeAnim;
  late Animation<Offset> _slideAnim;

  @override
  void initState() {
    super.initState();
    _ctrl = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 600),
    );
    _fadeAnim  = CurvedAnimation(parent: _ctrl, curve: Curves.easeOut);
    _slideAnim = Tween<Offset>(begin: const Offset(0, 0.08), end: Offset.zero)
        .animate(CurvedAnimation(parent: _ctrl, curve: Curves.easeOut));

    _init();
  }

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  Future<void> _init() async {
    final seen = await StorageService.hasSeenOnboarding();
    final city = await StorageService.getSavedCity();
    if (seen && city != null && mounted) {
      context.go('/home');
      return;
    }
    await _loadCities();
    _ctrl.forward();
  }

  Future<void> _loadCities() async {
    try {
      final data = await SupabaseService.getCities();
      setState(() {
        _cities = data.isNotEmpty
            ? data.map((c) => {'name': c['name'] as String, 'slug': c['slug'] as String}).toList()
            : kCities.map((c) => Map<String, dynamic>.from(c)).toList();
        _loading = false;
      });
    } catch (_) {
      setState(() {
        _cities = kCities.map((c) => Map<String, dynamic>.from(c)).toList();
        _loading = false;
      });
    }
  }

  Future<void> _continue() async {
    if (_selectedCity == null) return;
    await StorageService.saveCity(_selectedCity!);
    await StorageService.markOnboardingSeen();
    if (mounted) context.go('/home');
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: SafeArea(
        child: Column(
          children: [
            // ── Hero ──
            FadeTransition(
              opacity: _fadeAnim,
              child: Padding(
                padding: const EdgeInsets.fromLTRB(24, 40, 24, 24),
                child: Column(
                  children: [
                    const AppLogo(size: 80),
                    const SizedBox(height: 20),
                    Text('Bienvenue',
                        style: AppTextStyles.fraunces(size: 32, weight: FontWeight.w600)),
                    const SizedBox(height: 8),
                    Text(
                      'Trouvez les distributions alimentaires\nprès de votre campus',
                      textAlign: TextAlign.center,
                      style: AppTextStyles.inter(size: 15, color: AppColors.warmGray),
                    ),
                  ],
                ),
              ),
            ),

            // ── Panel ville ──
            Expanded(
              child: SlideTransition(
                position: _slideAnim,
                child: FadeTransition(
                  opacity: _fadeAnim,
                  child: Container(
                    width: double.infinity,
                    padding: const EdgeInsets.fromLTRB(20, 24, 20, 32),
                    decoration: const BoxDecoration(
                      color: AppColors.white,
                      borderRadius: BorderRadius.vertical(top: Radius.circular(28)),
                      boxShadow: [
                        BoxShadow(
                          color: Color(0x18000000),
                          blurRadius: 20,
                          offset: Offset(0, -4),
                        ),
                      ],
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          'Sélectionnez votre ville',
                          style: AppTextStyles.inter(
                            size: 16,
                            weight: FontWeight.w600,
                          ),
                        ),
                        const SizedBox(height: 16),
                        if (_loading)
                          const Center(
                            child: CircularProgressIndicator(color: AppColors.terracotta),
                          )
                        else
                          Expanded(
                            child: GridView.builder(
                              gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                                crossAxisCount: 2,
                                crossAxisSpacing: 10,
                                mainAxisSpacing: 10,
                                childAspectRatio: 2.8,
                              ),
                              itemCount: _cities.length,
                              itemBuilder: (_, i) {
                                final city = _cities[i];
                                final selected = _selectedCity?['slug'] == city['slug'];
                                return GestureDetector(
                                  onTap: () => setState(() => _selectedCity = {
                                    'name': city['name'] as String,
                                    'slug': city['slug'] as String,
                                  }),
                                  child: AnimatedContainer(
                                    duration: const Duration(milliseconds: 200),
                                    alignment: Alignment.center,
                                    decoration: BoxDecoration(
                                      color: selected ? AppColors.sage : AppColors.white,
                                      borderRadius: BorderRadius.circular(14),
                                      border: Border.all(
                                        color: selected ? AppColors.sage : AppColors.border,
                                        width: 2,
                                      ),
                                    ),
                                    child: Text(
                                      city['name'] as String,
                                      style: AppTextStyles.inter(
                                        size: 14,
                                        weight: FontWeight.w500,
                                        color: selected ? AppColors.white : AppColors.darkGray,
                                      ),
                                    ),
                                  ),
                                );
                              },
                            ),
                          ),
                        const SizedBox(height: 16),
                        // Bouton continuer
                        SizedBox(
                          width: double.infinity,
                          child: AnimatedOpacity(
                            opacity: _selectedCity != null ? 1.0 : 0.45,
                            duration: const Duration(milliseconds: 200),
                            child: ElevatedButton(
                              onPressed: _selectedCity != null ? _continue : null,
                              style: ElevatedButton.styleFrom(
                                backgroundColor: AppColors.terracotta,
                                foregroundColor: AppColors.white,
                                padding: const EdgeInsets.symmetric(vertical: 16),
                                shape: const StadiumBorder(),
                                elevation: 2,
                              ),
                              child: Text(
                                'Découvrir les distributions →',
                                style: AppTextStyles.inter(
                                  size: 16,
                                  weight: FontWeight.w500,
                                  color: AppColors.white,
                                ),
                              ),
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
