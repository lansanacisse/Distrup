import 'package:flutter/material.dart';
import '../constants/theme.dart';
import '../services/supabase_service.dart';

class SuggestScreen extends StatefulWidget {
  const SuggestScreen({super.key});

  @override
  State<SuggestScreen> createState() => _SuggestScreenState();
}

class _SuggestScreenState extends State<SuggestScreen> {
  final _name      = TextEditingController();
  final _address   = TextEditingController();
  final _city      = TextEditingController();
  final _zip       = TextEditingController();
  final _dayOfWeek = TextEditingController();
  final _time      = TextEditingController();
  final _contact   = TextEditingController();
  final _email     = TextEditingController();
  final _phone     = TextEditingController();
  final _desc      = TextEditingController();
  String _frequency = 'weekly';
  bool _loading   = false;
  bool _submitted = false;

  static const _freqOptions = [
    {'value': 'daily',    'label': 'Quotidien'},
    {'value': 'weekly',   'label': 'Hebdomadaire'},
    {'value': 'biweekly', 'label': 'Bimensuel'},
    {'value': 'monthly',  'label': 'Mensuel'},
  ];

  bool get _isValid =>
      _name.text.trim().isNotEmpty &&
      _city.text.trim().isNotEmpty &&
      _address.text.trim().isNotEmpty;

  Future<void> _submit() async {
    if (!_isValid) return;
    setState(() => _loading = true);
    try {
      await SupabaseService.sendSuggestion({
        'name':        _name.text.trim(),
        'description': _desc.text.trim().isEmpty ? null : _desc.text.trim(),
        'city':        _city.text.trim(),
        'contact':     _contact.text.trim().isEmpty ? null : _contact.text.trim(),
        'status':      'pending',
        'submitted_at': DateTime.now().toIso8601String(),
      });
      setState(() { _submitted = true; _loading = false; });
    } catch (e) {
      setState(() => _loading = false);
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Une erreur est survenue. Réessayez.')),
        );
      }
    }
  }

  void _reset() {
    for (final c in [_name, _address, _city, _zip, _dayOfWeek, _time, _contact, _email, _phone, _desc]) {
      c.clear();
    }
    setState(() { _submitted = false; _frequency = 'weekly'; });
  }

  @override
  void dispose() {
    for (final c in [_name, _address, _city, _zip, _dayOfWeek, _time, _contact, _email, _phone, _desc]) {
      c.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    if (_submitted) return _buildSuccess();
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(16, 24, 16, 48),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              // Header
              Padding(
                padding: const EdgeInsets.symmetric(horizontal: 4),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Suggérer une association',
                        style: AppTextStyles.fraunces(size: 28, weight: FontWeight.w600)),
                    const SizedBox(height: 6),
                    Text('Aidez-nous à enrichir notre base de données',
                        style: AppTextStyles.inter(size: 14, color: AppColors.warmGray)),
                  ],
                ),
              ),
              const SizedBox(height: 24),
              _field('Nom de l\'association', _name, required: true,
                  hint: 'Ex: Les Restos du Cœur'),
              _field('Adresse', _address, required: true,
                  hint: '12 rue de Belleville'),
              Row(children: [
                Expanded(child: _field('Ville', _city, required: true, hint: 'Paris')),
                const SizedBox(width: 12),
                Expanded(child: _field('Code postal', _zip, required: true,
                    hint: '75020', keyboard: TextInputType.number)),
              ]),
              _buildFrequency(),
              Row(children: [
                Expanded(child: _field('Jour', _dayOfWeek, hint: 'Mercredi')),
                const SizedBox(width: 12),
                Expanded(child: _field('Horaires', _time, required: true, hint: '14h-17h')),
              ]),
              _field('Personne de contact', _contact, required: true, hint: 'Marie Dubois'),
              _field('Email', _email, hint: 'contact@association.fr',
                  keyboard: TextInputType.emailAddress),
              _field('Téléphone', _phone, hint: '01 42 45 67 89',
                  keyboard: TextInputType.phone),
              _field('Description', _desc, hint: 'Décrivez brièvement l\'association...',
                  maxLines: 4),
              // Note
              Container(
                margin: const EdgeInsets.symmetric(vertical: 16),
                padding: const EdgeInsets.all(12),
                decoration: BoxDecoration(
                  color: AppColors.sage.withOpacity(0.12),
                  borderRadius: BorderRadius.circular(10),
                ),
                child: Text(
                  '* Champs obligatoires. Votre suggestion sera examinée avant publication.',
                  style: AppTextStyles.inter(size: 12, color: AppColors.sage),
                ),
              ),
              // Bouton
              SizedBox(
                width: double.infinity,
                child: AnimatedOpacity(
                  opacity: _isValid ? 1.0 : 0.45,
                  duration: const Duration(milliseconds: 200),
                  child: ElevatedButton(
                    onPressed: _isValid && !_loading ? _submit : null,
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppColors.terracotta,
                      foregroundColor: AppColors.white,
                      padding: const EdgeInsets.symmetric(vertical: 16),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
                    ),
                    child: _loading
                        ? const SizedBox(width: 22, height: 22,
                            child: CircularProgressIndicator(color: Colors.white, strokeWidth: 2))
                        : Text('Envoyer ma suggestion',
                            style: AppTextStyles.inter(
                                size: 16, weight: FontWeight.w500, color: AppColors.white)),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _field(String label, TextEditingController ctrl, {
    bool required = false,
    String? hint,
    TextInputType keyboard = TextInputType.text,
    int maxLines = 1,
  }) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 14),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('$label${required ? ' *' : ''}',
              style: AppTextStyles.inter(size: 14, weight: FontWeight.w600)),
          const SizedBox(height: 6),
          TextField(
            controller: ctrl,
            keyboardType: keyboard,
            maxLines: maxLines,
            style: AppTextStyles.inter(size: 15),
            onChanged: (_) => setState(() {}),
            decoration: InputDecoration(
              hintText: hint,
              hintStyle: AppTextStyles.inter(size: 15, color: AppColors.warmGray),
              filled: true,
              fillColor: AppColors.white,
              border: OutlineInputBorder(
                borderRadius: BorderRadius.circular(12),
                borderSide: BorderSide(color: AppColors.border),
              ),
              enabledBorder: OutlineInputBorder(
                borderRadius: BorderRadius.circular(12),
                borderSide: BorderSide(color: AppColors.border),
              ),
              focusedBorder: OutlineInputBorder(
                borderRadius: BorderRadius.circular(12),
                borderSide: const BorderSide(color: AppColors.terracotta, width: 1.5),
              ),
              contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildFrequency() {
    return Padding(
      padding: const EdgeInsets.only(bottom: 14),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Fréquence *',
              style: AppTextStyles.inter(size: 14, weight: FontWeight.w600)),
          const SizedBox(height: 8),
          Wrap(
            spacing: 8, runSpacing: 6,
            children: _freqOptions.map((opt) {
              final active = _frequency == opt['value'];
              return GestureDetector(
                onTap: () => setState(() => _frequency = opt['value']!),
                child: AnimatedContainer(
                  duration: const Duration(milliseconds: 150),
                  padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                  decoration: BoxDecoration(
                    color: active ? AppColors.terracotta : AppColors.muted,
                    borderRadius: BorderRadius.circular(10),
                  ),
                  child: Text(opt['label']!,
                      style: AppTextStyles.inter(
                        size: 13,
                        weight: FontWeight.w500,
                        color: active ? AppColors.white : AppColors.darkGray,
                      )),
                ),
              );
            }).toList(),
          ),
        ],
      ),
    );
  }

  Widget _buildSuccess() {
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: Center(
        child: Padding(
          padding: const EdgeInsets.all(40),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Container(
                width: 80, height: 80,
                decoration: const BoxDecoration(color: AppColors.sage, shape: BoxShape.circle),
                child: const Center(child: Text('✅', style: TextStyle(fontSize: 36))),
              ),
              const SizedBox(height: 16),
              Text('Merci !',
                  style: AppTextStyles.fraunces(size: 28, weight: FontWeight.w600)),
              const SizedBox(height: 8),
              Text(
                'Votre suggestion a été envoyée avec succès.\nNous l\'étudierons avant publication.',
                style: AppTextStyles.inter(size: 15, color: AppColors.warmGray),
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: 24),
              ElevatedButton(
                onPressed: _reset,
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppColors.sage,
                  foregroundColor: AppColors.white,
                  padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 14),
                  shape: const StadiumBorder(),
                ),
                child: Text('Faire une autre suggestion',
                    style: AppTextStyles.inter(
                        size: 15, weight: FontWeight.w500, color: AppColors.white)),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
