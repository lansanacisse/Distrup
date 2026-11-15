import 'package:flutter/material.dart';
import '../../constants/theme.dart';

class PrivacyScreen extends StatelessWidget {
  const PrivacyScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppColors.cream,
      appBar: AppBar(
        backgroundColor: AppColors.cream,
        elevation: 0,
        title: Text('Confidentialité',
            style: AppTextStyles.inter(size: 18, weight: FontWeight.w600)),
        leading: IconButton(
          icon:      const Icon(Icons.arrow_back, color: AppColors.darkGray),
          onPressed: () => Navigator.pop(context),
        ),
      ),
      body: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(20, 8, 20, 48),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const _Section(
              title: 'Notre engagement',
              body:  "foodCampus a été conçu dans le respect de la vie privée de ses utilisateurs. "
                     "Nous ne recueillons, ne stockons et ne vendons aucune donnée personnelle.",
            ),
            const _Section(
              title: 'Données personnelles',
              body:  "foodCampus ne demande pas la création d'un compte et ne recueille aucune "
                     "donnée personnelle. Nous ne connaissons ni votre identité, ni votre adresse "
                     "e-mail, ni votre numéro de téléphone, ni votre position.",
            ),
            const _Section(
              title: "Fonctionnement de l'application",
              body:  "L'application peut mémoriser certains choix directement sur votre appareil, "
                     "comme la ville sélectionnée ou vos favoris, afin d'améliorer votre expérience. "
                     "Ces informations restent locales à votre téléphone.",
            ),
            const _Section(
              title: 'Suggestions envoyées',
              body:  "Si vous soumettez une suggestion d'association, les informations saisies "
                     "(nom, ville, adresse éventuelle, fréquence, horaires, description) sont "
                     "utilisées uniquement pour vérifier et enrichir la base d'information de "
                     "l'application. Aucune donnée permettant de vous identifier n'est demandée.\n\n"
                     "Pour limiter les abus, l'envoi crée un identifiant anonyme aléatoire "
                     "(Firebase Authentication, Google) associé à vos suggestions. Il ne contient "
                     "ni nom, ni e-mail, ni numéro de téléphone, et sert uniquement à espacer "
                     "les envois. Les données sont hébergées sur Google Cloud Firestore.",
            ),
            const _Section(
              title: 'Contact',
              body:  "Pour toute question relative à la confidentialité, contactez-nous via "
                     "foodcampus.dev@gmail.com",
            ),
            const SizedBox(height: 8),
            Text('Dernière mise à jour : novembre 2026',
                style: AppTextStyles.inter(size: 12, color: AppColors.warmGray)),
          ],
        ),
      ),
    );
  }
}

class _Section extends StatelessWidget {
  final String title;
  final String body;
  const _Section({required this.title, required this.body});

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(title,
              style: AppTextStyles.inter(size: 15, weight: FontWeight.w700)),
          const SizedBox(height: 6),
          Text(body,
              style: AppTextStyles.inter(size: 14, color: AppColors.warmGray)),
        ],
      ),
    );
  }
}
