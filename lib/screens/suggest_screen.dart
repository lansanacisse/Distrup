import 'package:flutter/material.dart';
import '../constants/theme.dart';
import '../services/storage_service.dart';
import '../services/supabase_service.dart';

class SuggestScreen extends StatefulWidget {
  const SuggestScreen({super.key});

  @override
  State<SuggestScreen> createState() => _SuggestScreenState();
}

class _SuggestScreenState extends State<SuggestScreen> {
  static const _minSuggestionInterval = Duration(minutes: 2);
  static const _maxFieldLength = 200;
  static const _maxDescriptionLength = 800;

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

  bool get _isValid => _isValidName(_name.text) && _isValidCity(_city.text);

  String _normalize(String value) =>
      value.trim().replaceAll(RegExp(r'\s+'), ' ');

  bool _isValidName(String value) {
    final normalized = _normalize(value);
    return normalized.isNotEmpty && normalized.length <= _maxFieldLength;
  }

  bool _isValidCity(String value) {
    final normalized = _normalize(value);
    return normalized.isNotEmpty && normalized.length <= 120;
  }

  bool _isValidOptionalField(String value, int maxLength) =>
      _normalize(value).length <= maxLength;

  bool get _hasValidOptionalFields =>
      _isValidOptionalField(_address.text, _maxFieldLength) &&
      _isValidOptionalField(_day.text, 60) &&
      _isValidOptionalField(_time.text, 60) &&
      _isValidOptionalField(_desc.text, _maxDescriptionLength);

  bool get _isRateLimited {
    final last = StorageService.getLastSuggestionAt();
    if (last == null) return false;
    return DateTime.now().difference(last) < _minSuggestionInterval;
  }

  @override
  void dispose() {
    for (final c in [_name, _address, _city, _day, _time, _desc]) {
      c.dispose();
    }
    super.dispose();
  }

  Future<void> _submit() async {
    if (!_isValid) return;
    if (!_hasValidOptionalFields) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
            content: Text('Certains champs sont invalides ou trop longs.')),
      );
      return;
    }
    if (_isRateLimited) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
            content: Text('Veuillez patienter avant une nouvelle suggestion.')),
      );
      return;
    }

    final name = _normalize(_name.text);
    final city = _normalize(_city.text);
    final address = _normalize(_address.text);
    final day = _normalize(_day.text);
    final time = _normalize(_time.text);
    final description = _normalize(_desc.text);

    setState(() => _loading = true);
    final ok = await SupabaseService.sendSuggestion({
      'name': name,
      'address': address.isEmpty ? null : address,
      'city': city,
      'frequency': _frequency,
      'day': day.isEmpty ? null : day,
      'time': time.isEmpty ? null : time,
      'description': description.isEmpty ? null : description,
      'client_fingerprint': StorageService.getClientFingerprint(),
    });
    if (!mounted) return;
    if (ok) {
      await StorageService.setLastSuggestionAt(DateTime.now());
      if (!mounted) return;
      setState(() {
        _submitted = true;
        _loading = false;
      });
    } else {
      setState(() => _loading = false);
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Une erreur est survenue. Réessayez.')),
      );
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
                  hint: 'Ex: Les Restos du Cœur',
                  onChanged: () => setState(() {})),
              const SizedBox(height: 14),
              _Field(
                  label: 'Adresse',
                  ctrl: _address,
                  hint: '12 rue de Belleville',
                  onChanged: () => setState(() {})),
              const SizedBox(height: 14),
              _Field(
                  label: 'Ville *',
                  ctrl: _city,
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
                        hint: 'Mercredi',
                        onChanged: () => setState(() {}))),
                const SizedBox(width: 12),
                Expanded(
                    child: _Field(
                        label: 'Horaires',
                        ctrl: _time,
                        hint: '14h–17h',
                        onChanged: () => setState(() {}))),
              ]),
              const SizedBox(height: 14),
              _Field(
                  label: 'Description',
                  ctrl: _desc,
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
  final VoidCallback onChanged;

  const _Field({
    required this.label,
    required this.ctrl,
    required this.onChanged,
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
          maxLength: maxLines > 1
              ? _SuggestScreenState._maxDescriptionLength
              : _SuggestScreenState._maxFieldLength,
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
