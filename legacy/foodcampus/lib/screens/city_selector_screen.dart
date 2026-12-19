import 'package:flutter/material.dart';
import '../constants/theme.dart';
import '../models/city.dart';
import '../services/data_service.dart';

class CitySelectorScreen extends StatefulWidget {
  final City? current;
  const CitySelectorScreen({super.key, this.current});

  @override
  State<CitySelectorScreen> createState() => _CitySelectorScreenState();
}

class _CitySelectorScreenState extends State<CitySelectorScreen> {
  List<City> _cities = [];
  String                    _search = '';
  final _ctrl = TextEditingController();

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    // getCities() renvoie la liste de secours en cas d'erreur.
    final cities = await DataService.getCities();
    if (!mounted) return;
    setState(() => _cities = cities);
  }

  List<City> get _filtered => _cities
      .where((c) => c.name.toLowerCase().contains(_search.toLowerCase()))
      .toList();

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      appBar: AppBar(
        backgroundColor: AppColors.cream,
        elevation: 0,
        title: Text('Choisir une ville',
            style: AppTextStyles.inter(size: 20, weight: FontWeight.w600)),
        leading: IconButton(
          icon:      const Icon(Icons.close, color: AppColors.darkGray),
          onPressed: () => Navigator.pop(context),
        ),
      ),
      body: Column(
        children: [
          _buildSearchBar(),
          Expanded(child: _buildList()),
        ],
      ),
    );
  }

  Widget _buildSearchBar() {
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
      child: Container(
        decoration: BoxDecoration(
          color:        AppColors.white,
          borderRadius: BorderRadius.circular(12),
          border:       Border.all(color: AppColors.border),
        ),
        child: TextField(
          controller: _ctrl,
          autofocus:  true,
          onChanged:  (v) => setState(() => _search = v),
          style: AppTextStyles.inter(size: 15),
          decoration: InputDecoration(
            hintText:       'Rechercher une ville...',
            hintStyle:      AppTextStyles.inter(size: 15, color: AppColors.warmGray),
            prefixIcon:     const Icon(Icons.search, color: AppColors.warmGray),
            border:         InputBorder.none,
            contentPadding: const EdgeInsets.symmetric(vertical: 14),
          ),
        ),
      ),
    );
  }

  Widget _buildList() {
    return ListView.separated(
      itemCount: _filtered.length,
      separatorBuilder: (_, __) => Divider(height: 1, color: AppColors.border),
      itemBuilder: (_, i) {
        final city     = _filtered[i];
        final selected = widget.current?.slug == city.slug;
        return ListTile(
          tileColor: selected ? AppColors.sage.withValues(alpha: 0.1) : null,
          title: Text(
            city.name,
            style: AppTextStyles.inter(
              size:   16,
              weight: selected ? FontWeight.w600 : FontWeight.w400,
              color:  selected ? AppColors.sage  : AppColors.darkGray,
            ),
          ),
          trailing: selected
              ? const Icon(Icons.check, color: AppColors.sage, size: 20)
              : null,
          onTap: () => Navigator.pop(context, city),
        );
      },
    );
  }
}
