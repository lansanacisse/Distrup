import 'package:flutter/material.dart';
import '../constants/theme.dart';
import '../models/suggestion.dart';
import '../services/storage_service.dart';
import '../services/data_service.dart';

class SuggestScreen extends StatefulWidget {
  const SuggestScreen({super.key});

  @override
  State<SuggestScreen> createState() => _SuggestScreenState();
}

class _SuggestScreenState extends State<SuggestScreen> {
  final _name = TextEditingController();
  final _address = TextEditingController();
  final _city = TextEditingController();
  final _day = TextEditingController();
  final _time = TextEditingController();
  final _desc = TextEditingController();

  String _frequency = 'weekly';
  bool _loading = false;
  bool _submitted = false;

  static const _freqOptions = [
    {'value': 'weekly', 'label': 'Par semaine'},
    {'value': 'monthly', 'label': 'Par mois'},
  ];

  /// Suggestion normalisée à partir du formulaire. Les limites de champs
  /// vivent dans [Suggestion] et sont reprises par firestore.rules.
  Suggestion get _suggestion => Suggestion(
        name: _name.text,
        city: _city.text,
        frequency: _frequency,
        address: _address.text,
        day: _day.text,
        time: _time.text,
        description: _desc.text,
      );

  bool get _isValid {
    final s = _suggestion;
    return s.hasValidName && s.hasValidCity;
  }

  bool get _isRateLimited {
    final last = StorageService.getLastSuggestionAt();
    if (last == null) return false;
    return DateTime.now().difference(last) < Suggestion.minInterval;
  }

  @override
  void dispose() {
    for (final c in [_name, _address, _city, _day, _time, _desc]) {
      c.dispose();
    }
    super.dispose();
  }

  void _showMessage(String text) {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(text)));
  }

  Future<void> _submit() async {
    final suggestion = _suggestion;
    if (!suggestion.isValid) {
      _showMessage('Certains champs sont invalides ou trop longs.');
      return;
    }
    if (_isRateLimited) {
      _showMessage(const RateLimitedException().message);
      return;
    }

    setState(() => _loading = true);
    try {
      await DataService.sendSuggestion(suggestion);
      await StorageService.setLastSuggestionAt(DateTime.now());
      if (!mounted) return;
      setState(() {
        _submitted = true;
        _loading = false;
      });
    } on DataException catch (e) {
      if (!mounted) return;
      setState(() => _loading = false);
      _showMessage(e.message);
    }
  }

  void _reset() {
    for (final c in [_name, _address, _city, _day, _time, _desc]) {
      c.clear();
    }
    setState(() {
      _submitted = false;
      _frequency = 'weekly';
    });
  }

  @override
  Widget build(BuildContext context) {
    if (_submitted) return _buildSuccess();
    return Scaffold(
      backgroundColor: AppColors.cream,
      body: SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(20, 28, 20, 48),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Suggérer',
                  style:
                      AppTextStyles.inter(size: 28, weight: FontWeight.w800)),
              const SizedBox(height: 4),
              Text('Enrichissez notre base de données',
                  style:
                      AppTextStyles.inter(size: 14, color: AppColors.warmGray)),
              const SizedBox(height: 28),
              _Field(
                  label: "Nom de l'association *",
                  ctrl: _name,
                  maxLength: Suggestion.maxName,
                  hint: 'Ex: Les Restos du Cœur',
                  onChanged: () => setState(() {})),
              const SizedBox(height: 14),
              _Field(
                  label: 'Adresse',
                  ctrl: _address,
                  maxLength: Suggestion.maxAddress,
                  hint: '12 rue de Belleville',
                  onChanged: () => setState(() {})),
              const SizedBox(height: 14),
              _Field(
                  label: 'Ville *',
                  ctrl: _city,
                  maxLength: Suggestion.maxCity,
                  hint: 'Paris',
                  onChanged: () => setState(() {})),
              const SizedBox(height: 14),
              _buildFrequencyPicker(),
              const SizedBox(height: 14),
              Row(children: [
                Expanded(
                    child: _Field(
                        label: 'Jour',
                        ctrl: _day,
                        maxLength: Suggestion.maxDay,
                        hint: 'Mercredi',
                        onChanged: () => setState(() {}))),
                const SizedBox(width: 12),
                Expanded(
                    child: _Field(
                        label: 'Horaires',
                        ctrl: _time,
                        maxLength: Suggestion.maxTime,
                        hint: '14h–17h',
                        onChanged: () => setState(() {}))),
              ]),
              const SizedBox(height: 14),
              _Field(
                  label: 'Description',
                  ctrl: _desc,
                  maxLength: Suggestion.maxDescription,
                  hint: "Décrivez brièvement l'association...",
                  maxLines: 3,
                  onChanged: () => setState(() {})),
              const SizedBox(height: 28),
              _buildSubmitButton(),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildFrequencyPicker() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text('Fréquence',
            style: AppTextStyles.inter(size: 14, weight: FontWeight.w600)),
        const SizedBox(height: 8),
        Row(
          children: _freqOptions.map((opt) {
            final active = _frequency == opt['value'];
            final isFirst = opt['value'] == 'weekly';
            return Expanded(
              child: GestureDetector(
                onTap: () => setState(() => _frequency = opt['value']!),
                child: AnimatedContainer(
                  duration: const Duration(milliseconds: 150),
                  margin: EdgeInsets.only(right: isFirst ? 8 : 0),
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    color: active ? AppColors.terracotta : AppColors.white,
                    borderRadius: BorderRadius.circular(12),
                    border: Border.all(
                      color: active ? AppColors.terracotta : AppColors.border,
                      width: 1.5,
                    ),
                  ),
                  child: Text(opt['label']!,
                      style: AppTextStyles.inter(
                        size: 14,
                        weight: FontWeight.w500,
                        color: active ? AppColors.white : AppColors.darkGray,
                      )),
                ),
              ),
            );
          }).toList(),
        ),
      ],
    );
  }

  Widget _buildSubmitButton() {
    return AnimatedOpacity(
      opacity: _isValid ? 1.0 : 0.4,
      duration: const Duration(milliseconds: 200),
      child: SizedBox(
        width: double.infinity,
        child: ElevatedButton(
          onPressed: _isValid && !_loading ? _submit : null,
          style: ElevatedButton.styleFrom(
            backgroundColor: AppColors.terracotta,
            foregroundColor: AppColors.white,
            padding: const EdgeInsets.symmetric(vertical: 16),
            shape:
                RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
            elevation: 0,
          ),
          child: _loading
              ? const SizedBox(
                  width: 22,
                  height: 22,
                  child: CircularProgressIndicator(
                      color: Colors.white, strokeWidth: 2))
              : Text('Envoyer',
                  style: AppTextStyles.inter(
                      size: 16,
                      weight: FontWeight.w600,
                      color: AppColors.white)),
        ),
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
                width: 72,
                height: 72,
                decoration: const BoxDecoration(
                    color: AppColors.sage, shape: BoxShape.circle),
                child: const Center(
                  child: Text('✓',
                      style: TextStyle(
                          fontSize: 32,
                          color: Colors.white,
                          fontWeight: FontWeight.w800)),
                ),
              ),
              const SizedBox(height: 20),
              Text('Merci !',
                  style:
                      AppTextStyles.inter(size: 28, weight: FontWeight.w800)),
              const SizedBox(height: 8),
              Text(
                "Votre suggestion a été envoyée.\nNous l'examinerons avant publication.",
                style: AppTextStyles.inter(size: 14, color: AppColors.warmGray),
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: 28),
              ElevatedButton(
                onPressed: _reset,
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppColors.sage,
                  foregroundColor: AppColors.white,
                  padding:
                      const EdgeInsets.symmetric(horizontal: 24, vertical: 14),
                  shape: const StadiumBorder(),
                  elevation: 0,
                ),
                child: Text('Nouvelle suggestion',
                    style: AppTextStyles.inter(
                        size: 15,
                        weight: FontWeight.w500,
                        color: AppColors.white)),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _Field extends StatelessWidget {
  final String label;
  final TextEditingController ctrl;
  final String? hint;
  final int maxLines;
  final int maxLength;
  final VoidCallback onChanged;

  const _Field({
    required this.label,
    required this.ctrl,
    required this.onChanged,
    required this.maxLength,
    this.hint,
    this.maxLines = 1,
  });

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label,
            style: AppTextStyles.inter(size: 14, weight: FontWeight.w600)),
        const SizedBox(height: 6),
        TextField(
          controller: ctrl,
          maxLines: maxLines,
          maxLength: maxLength,
          style: AppTextStyles.inter(size: 15),
          onChanged: (_) => onChanged(),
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
              borderSide:
                  const BorderSide(color: AppColors.terracotta, width: 1.5),
            ),
            contentPadding:
                const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
          ),
        ),
      ],
    );
  }
}
