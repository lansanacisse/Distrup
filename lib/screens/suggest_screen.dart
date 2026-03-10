import 'package:flutter/material.dart';
import '../constants/theme.dart';
import '../services/supabase_service.dart';

class SuggestScreen extends StatefulWidget {
  const SuggestScreen({super.key});

  @override
  State<SuggestScreen> createState() => _SuggestScreenState();
}

class _SuggestScreenState extends State<SuggestScreen> {
  final _name    = TextEditingController();
  final _address = TextEditingController();
  final _city    = TextEditingController();
  final _day     = TextEditingController();
  final _time    = TextEditingController();
  final _desc    = TextEditingController();

  String _frequency = 'weekly';
  bool   _loading   = false;
  bool   _submitted = false;

  static const _freqOptions = [
    {'value': 'weekly',  'label': 'Par semaine'},
    {'value': 'monthly', 'label': 'Par mois'},
  ];

  bool get _isValid =>
      _name.text.trim().isNotEmpty && _city.text.trim().isNotEmpty;

  @override
  void dispose() {
    for (final c in [_name, _address, _city, _day, _time, _desc]) c.dispose();
    super.dispose();
  }

  // ── Actions ───────────────────────────────────────────────────────────────

  Future<void> _submit() async {
    if (!_isValid) return;
    setState(() => _loading = true);
    try {
      await SupabaseService.sendSuggestion({
        'name':         _name.text.trim(),
        'address':      _address.text.trim().isEmpty ? null : _address.text.trim(),
        'city':         _city.text.trim(),
        'frequency':    _frequency,
        'day':          _day.text.trim().isEmpty  ? null : _day.text.trim(),
        'time':         _time.text.trim().isEmpty ? null : _time.text.trim(),
        'description':  _desc.text.trim().isEmpty ? null : _desc.text.trim(),
        'status':       'pending',
        'submitted_at': DateTime.now().toIso8601String(),
      });
      setState(() { _submitted = true; _loading = false; });
    } catch (_) {
      setState(() => _loading = false);
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Une erreur est survenue. Réessayez.')),
        );
      }
    }
  }

  void _reset() {
    for (final c in [_name, _address, _city, _day, _time, _desc]) c.clear();
    setState(() { _submitted = false; _frequency = 'weekly'; });
  }

  // ── Build ─────────────────────────────────────────────────────────────────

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
                  style: AppTextStyles.inter(size: 28, weight: FontWeight.w700)),
              const SizedBox(height: 4),
              Text('Enrichissez notre base de données',
                  style: AppTextStyles.inter(size: 14, color: AppColors.warmGray)),
              const SizedBox(height: 28),

              _Field(label: "Nom de l'association *", ctrl: _name,
                  hint: 'Ex: Les Restos du Cœur', onChanged: () => setState(() {})),
              const SizedBox(height: 14),

              _Field(label: 'Adresse', ctrl: _address,
                  hint: '12 rue de Belleville', onChanged: () => setState(() {})),
              const SizedBox(height: 14),

              _Field(label: 'Ville *', ctrl: _city, hint: 'Paris',
                  onChanged: () => setState(() {})),
              const SizedBox(height: 14),

              _buildFrequencyPicker(),
              const SizedBox(height: 14),

              Row(children: [
                Expanded(child: _Field(label: 'Jour', ctrl: _day, hint: 'Mercredi',
                    onChanged: () => setState(() {}))),
                const SizedBox(width: 12),
                Expanded(child: _Field(label: 'Horaires', ctrl: _time, hint: '14h–17h',
                    onChanged: () => setState(() {}))),
              ]),
              const SizedBox(height: 14),

              _Field(label: 'Description', ctrl: _desc,
                  hint: "Décrivez brièvement l'association...",
                  maxLines: 3, onChanged: () => setState(() {})),
              const SizedBox(height: 28),

              _buildSubmitButton(),
            ],
          ),
        ),
      ),
    );
  }

  // ── Widgets ───────────────────────────────────────────────────────────────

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
                  margin:   EdgeInsets.only(right: isFirst ? 8 : 0),
                  padding:  const EdgeInsets.symmetric(vertical: 12),
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    color:        active ? AppColors.terracotta : AppColors.white,
                    borderRadius: BorderRadius.circular(12),
                    border:       Border.all(
                      color: active ? AppColors.terracotta : AppColors.border,
                      width: 1.5,
                    ),
                  ),
                  child: Text(opt['label']!,
                      style: AppTextStyles.inter(
                        size:   14,
                        weight: FontWeight.w500,
                        color:  active ? AppColors.white : AppColors.darkGray,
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
      opacity:  _isValid ? 1.0 : 0.4,
      duration: const Duration(milliseconds: 200),
      child: SizedBox(
        width: double.infinity,
        child: ElevatedButton(
          onPressed: _isValid && !_loading ? _submit : null,
          style: ElevatedButton.styleFrom(
            backgroundColor: AppColors.terracotta,
            foregroundColor: AppColors.white,
            padding:         const EdgeInsets.symmetric(vertical: 16),
            shape:  RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
            elevation: 0,
          ),
          child: _loading
              ? const SizedBox(
                  width: 22, height: 22,
                  child: CircularProgressIndicator(color: Colors.white, strokeWidth: 2))
              : Text('Envoyer',
                  style: AppTextStyles.inter(
                      size: 16, weight: FontWeight.w600, color: AppColors.white)),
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
                width: 72, height: 72,
                decoration: const BoxDecoration(
                    color: AppColors.sage, shape: BoxShape.circle),
                child: const Center(
                  child: Text('✓',
                      style: TextStyle(
                          fontSize: 32,
                          color:    Colors.white,
                          fontWeight: FontWeight.w700)),
                ),
              ),
              const SizedBox(height: 20),
              Text('Merci !',
                  style: AppTextStyles.inter(size: 26, weight: FontWeight.w700)),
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
                  padding:   const EdgeInsets.symmetric(horizontal: 24, vertical: 14),
                  shape:     const StadiumBorder(),
                  elevation: 0,
                ),
                child: Text('Nouvelle suggestion',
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

// ── Sub-widgets ───────────────────────────────────────────────────────────────

class _Field extends StatelessWidget {
  final String                 label;
  final TextEditingController  ctrl;
  final String?                hint;
  final TextInputType          keyboard;
  final int                    maxLines;
  final VoidCallback           onChanged;

  const _Field({
    required this.label,
    required this.ctrl,
    required this.onChanged,
    this.hint,
    this.keyboard = TextInputType.text,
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
          controller:   ctrl,
          keyboardType: keyboard,
          maxLines:     maxLines,
          style:        AppTextStyles.inter(size: 15),
          onChanged:    (_) => onChanged(),
          decoration: InputDecoration(
            hintText:       hint,
            hintStyle:      AppTextStyles.inter(size: 15, color: AppColors.warmGray),
            filled:         true,
            fillColor:      AppColors.white,
            border:         OutlineInputBorder(
              borderRadius: BorderRadius.circular(12),
              borderSide:   BorderSide(color: AppColors.border),
            ),
            enabledBorder:  OutlineInputBorder(
              borderRadius: BorderRadius.circular(12),
              borderSide:   BorderSide(color: AppColors.border),
            ),
            focusedBorder:  OutlineInputBorder(
              borderRadius: BorderRadius.circular(12),
              borderSide:   const BorderSide(color: AppColors.terracotta, width: 1.5),
            ),
            contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
          ),
        ),
      ],
    );
  }
}
