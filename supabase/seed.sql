-- Produit par scripts/supabase-seed.mjs, ne pas modifier à la main.
-- À exécuter une fois, après schema.sql.
BEGIN;

INSERT INTO public.cities (id, name, slug, postal_codes, region) VALUES
    ('72284121-bde2-494a-a50a-9570982122d6', 'Clermont-Ferrand', 'clermont-ferrand', ARRAY['63000', '63100']::text[], 'Auvergne-Rhône-Alpes'),
    ('ae859d67-e1e8-4657-a9e9-6aacbbd1dc2c', 'Dijon', 'dijon', ARRAY['21000']::text[], 'Bourgogne-Franche-Comté'),
    ('eb2c3602-1d6e-49a3-ae15-246b0a096122', 'Grenoble', 'grenoble', ARRAY['38000', '38100']::text[], 'Auvergne-Rhône-Alpes'),
    ('570c4d42-6104-4171-a832-e9ec7944e68e', 'Lille', 'lille', ARRAY['59000', '59160', '59260', '59777', '59800']::text[], 'Hauts-de-France'),
    ('d29f4652-d0a0-4393-aac6-452b7acc73e6', 'Lyon', 'lyon', ARRAY['69001', '69002', '69003', '69004', '69005', '69006', '69007', '69008', '69009']::text[], 'Auvergne-Rhône-Alpes'),
    ('022993c8-a03a-409e-a563-34b855fec6d2', 'Marseille', 'marseille', ARRAY['13001', '13002', '13003', '13004', '13005', '13006', '13007', '13008', '13009', '13010', '13011', '13012', '13013', '13014', '13015', '13016']::text[], 'Provence-Alpes-Côte d''Azur'),
    ('491d1df8-7181-4af7-a29d-7240cdb2be8f', 'Montpellier', 'montpellier', ARRAY['34000', '34070', '34080', '34090']::text[], 'Occitanie'),
    ('65501296-24fb-4846-a340-e18537e2c7bb', 'Nancy', 'nancy', ARRAY['54000', '54100', '54500']::text[], 'Grand Est'),
    ('8222959b-3423-47cf-ae3e-5a04d58967d1', 'Nantes', 'nantes', ARRAY['44000', '44100', '44200', '44300']::text[], 'Pays de la Loire'),
    ('92e50fb2-6b61-4410-abc0-d4e6b5e9eb40', 'Nice', 'nice', ARRAY['06000', '06100', '06200', '06300']::text[], 'Provence-Alpes-Côte d''Azur'),
    ('49c91e2c-7a7c-49a7-ac61-239eca11f01b', 'Paris', 'paris', ARRAY['75001', '75002', '75003', '75004', '75005', '75006', '75007', '75008', '75009', '75010', '75011', '75012', '75013', '75014', '75015', '75016', '75017', '75018', '75019', '75020', '75116']::text[], 'Île-de-France'),
    ('b6cc4ec7-954e-4d07-a38d-94e7e97a3470', 'Rennes', 'rennes', ARRAY['35000', '35200', '35700']::text[], 'Bretagne'),
    ('5b5751ca-cb99-4245-a24c-93eb5a1a2f35', 'Strasbourg', 'strasbourg', ARRAY['67000', '67100', '67200']::text[], 'Grand Est'),
    ('fb740fb9-26bf-44ce-a336-612ea2562cc0', 'Toulouse', 'toulouse', ARRAY['31000', '31100', '31200', '31300', '31400', '31500']::text[], 'Occitanie'),
    ('3c13afab-4a79-46ef-abb3-b23155aa687a', 'Tours', 'tours', ARRAY['37000', '37100', '37200']::text[], 'Centre-Val de Loire');

INSERT INTO public.association_categories (id, name, slug) VALUES
    ('7fd57f00-8c48-42ca-a7cd-58252a4c0eaf', 'Association étudiante', 'association-etudiante'),
    ('767eb6ab-da9f-46a8-a313-a322f1cea3c7', 'Association caritative', 'association-caritative'),
    ('f5212a6a-63ed-41ef-a0d0-f9c9c92626bf', 'Épicerie gratuite', 'epicerie-solidaire'),
    ('85a10e99-7434-4573-afd7-027bac5409f8', 'Cuisine solidaire', 'cuisine-solidaire');

SELECT public.save_association('a2eabbeb-8927-425a-8916-7aaee08a2a18', '{
 "name": "Cop1 Nancy",
 "slug": "cop1-nancy",
 "description": null,
 "address": "32 rue Sainte-Anne",
 "postal_code": "54000",
 "latitude": 48.688262,
 "longitude": 6.187952,
 "phone": null,
 "email": "nancy@cop1.fr",
 "website": "https://cop1.fr/ville/nancy/",
 "logo_url": null,
 "status": "published",
 "is_demo": false,
 "verified_at": "2026-12-19T12:00:00Z",
 "distributions": [
  {
   "title": "Panier alimentaire",
   "kind": "parcel",
   "frequency": "biweekly",
   "description": null,
   "schedule": "Toutes les deux semaines, reprise en janvier 2027",
   "access_conditions": "Inscription en ligne. Carte étudiante ou certificat de scolarité. Apportez un sac.",
   "registration_url": "https://linktr.ee/cop1nancy",
   "products": []
  }
 ],
 "opening_hours": [],
 "collection_points": [],
 "city_id": "65501296-24fb-4846-a340-e18537e2c7bb",
 "category_ids": [
  "7fd57f00-8c48-42ca-a7cd-58252a4c0eaf"
 ]
}'::jsonb);

SELECT public.save_association('b6963cce-25ef-4998-b1fb-580a6905a164', '{
 "name": "Secours populaire, Nancy",
 "slug": "secours-populaire-nancy",
 "description": null,
 "address": "67 rue Saint-Nicolas",
 "postal_code": "54000",
 "latitude": 48.688067,
 "longitude": 6.187428,
 "phone": "03 83 44 53 04",
 "email": "contact@spf54.org",
 "website": "https://www.secourspopulaire.fr/54/",
 "logo_url": null,
 "status": "published",
 "is_demo": false,
 "verified_at": "2026-12-19T12:00:00Z",
 "distributions": [
  {
   "title": "Distribution pour les étudiants",
   "kind": "parcel",
   "frequency": "weekly",
   "description": null,
   "schedule": "Mardi et mercredi, 17h - 19h30",
   "access_conditions": "Réservé aux étudiants. Inscription sur place ou 100 avenue du Général Leclerc.",
   "registration_url": "https://www.secourspopulaire.fr/54/",
   "products": []
  }
 ],
 "opening_hours": [
  {
   "weekday": 2,
   "opening_time": "17:00:00",
   "closing_time": "19:30:00"
  },
  {
   "weekday": 3,
   "opening_time": "17:00:00",
   "closing_time": "19:30:00"
  }
 ],
 "collection_points": [],
 "city_id": "65501296-24fb-4846-a340-e18537e2c7bb",
 "category_ids": [
  "767eb6ab-da9f-46a8-a313-a322f1cea3c7"
 ]
}'::jsonb);

SELECT public.save_association('70ca40a0-489c-4a94-baf7-edd02c088f2c', '{
 "name": "Restos du Cœur, Vandœuvre Aiguillettes",
 "slug": "restos-du-coeur-aiguillettes",
 "description": null,
 "address": "Boulevard des Aiguillettes, 54500 Vandœuvre-lès-Nancy",
 "postal_code": "54500",
 "latitude": null,
 "longitude": null,
 "phone": "03 72 74 50 38",
 "email": "ad54.vandoeuvre-aiguillettes@restosducoeur.org",
 "website": "https://ad54.restosducoeur.org/centres-departementaux/ad54-centre-dactivites-vandoeuvre-aiguillettes/",
 "logo_url": null,
 "status": "published",
 "is_demo": false,
 "verified_at": "2026-12-19T12:00:00Z",
 "distributions": [
  {
   "title": "Aide alimentaire",
   "kind": "parcel",
   "frequency": "weekly",
   "description": null,
   "schedule": "Centre ouvert mercredi et vendredi, 15h - 19h ; samedi, 9h30 - 12h",
   "access_conditions": "Réservé aux étudiants. Inscription au centre, avec vos justificatifs.",
   "registration_url": "https://ad54.restosducoeur.org/centres-departementaux/ad54-centre-dactivites-vandoeuvre-aiguillettes/",
   "products": []
  }
 ],
 "opening_hours": [
  {
   "weekday": 3,
   "opening_time": "15:00:00",
   "closing_time": "19:00:00"
  },
  {
   "weekday": 5,
   "opening_time": "15:00:00",
   "closing_time": "19:00:00"
  },
  {
   "weekday": 6,
   "opening_time": "09:30:00",
   "closing_time": "12:00:00"
  }
 ],
 "collection_points": [],
 "city_id": "65501296-24fb-4846-a340-e18537e2c7bb",
 "category_ids": [
  "767eb6ab-da9f-46a8-a313-a322f1cea3c7"
 ]
}'::jsonb);

SELECT public.save_association('e9231fa1-ad78-4c0d-bc18-c6501dc3b347', '{
 "name": "Restos du Cœur, Nancy Patton",
 "slug": "restos-du-coeur-nancy-patton",
 "description": null,
 "address": "12 rue de l''Armée Patton",
 "postal_code": "54000",
 "latitude": 48.690656,
 "longitude": 6.171404,
 "phone": "03 83 32 07 50",
 "email": "ad54.nancypatton@restosducoeur.org",
 "website": "https://ad54.restosducoeur.org/centres-departementaux/ad54-centre-dactivites-nancy-3/",
 "logo_url": null,
 "status": "published",
 "is_demo": false,
 "verified_at": "2026-12-19T12:00:00Z",
 "distributions": [
  {
   "title": "Aide alimentaire",
   "kind": "parcel",
   "frequency": "weekly",
   "description": null,
   "schedule": "Centre ouvert lundi, mardi et jeudi, 8h30 - 12h et 13h30 - 18h",
   "access_conditions": "Inscription au centre, avec vos justificatifs.",
   "registration_url": "https://ad54.restosducoeur.org/centres-departementaux/ad54-centre-dactivites-nancy-3/",
   "products": []
  }
 ],
 "opening_hours": [
  {
   "weekday": 1,
   "opening_time": "08:30:00",
   "closing_time": "12:00:00"
  },
  {
   "weekday": 1,
   "opening_time": "13:30:00",
   "closing_time": "18:00:00"
  },
  {
   "weekday": 2,
   "opening_time": "08:30:00",
   "closing_time": "12:00:00"
  },
  {
   "weekday": 2,
   "opening_time": "13:30:00",
   "closing_time": "18:00:00"
  },
  {
   "weekday": 4,
   "opening_time": "08:30:00",
   "closing_time": "12:00:00"
  },
  {
   "weekday": 4,
   "opening_time": "13:30:00",
   "closing_time": "18:00:00"
  }
 ],
 "collection_points": [],
 "city_id": "65501296-24fb-4846-a340-e18537e2c7bb",
 "category_ids": [
  "767eb6ab-da9f-46a8-a313-a322f1cea3c7"
 ]
}'::jsonb);

SELECT public.save_association('d9ca4f2b-ac1f-4ec3-8542-30bfe44fdf65', '{
 "name": "Restos du Cœur, Nancy Mihe",
 "slug": "restos-du-coeur-nancy-mihe",
 "description": null,
 "address": "17 rue Jean Mihe",
 "postal_code": "54100",
 "latitude": 48.70089,
 "longitude": 6.149623,
 "phone": "03 10 47 35 80",
 "email": "ad54.nancymihe@restosducoeur.org",
 "website": "https://ad54.restosducoeur.org/centres-departementaux/ad54-centre-dactivites-nancy/",
 "logo_url": null,
 "status": "published",
 "is_demo": false,
 "verified_at": "2026-12-19T12:00:00Z",
 "distributions": [
  {
   "title": "Aide alimentaire",
   "kind": "parcel",
   "frequency": "weekly",
   "description": null,
   "schedule": "Centre ouvert lundi, 13h30 - 16h30 ; mardi et jeudi, 9h - 12h et 13h30 - 16h30",
   "access_conditions": "Inscription au centre, avec vos justificatifs.",
   "registration_url": "https://ad54.restosducoeur.org/centres-departementaux/ad54-centre-dactivites-nancy/",
   "products": []
  }
 ],
 "opening_hours": [
  {
   "weekday": 1,
   "opening_time": "13:30:00",
   "closing_time": "16:30:00"
  },
  {
   "weekday": 2,
   "opening_time": "09:00:00",
   "closing_time": "12:00:00"
  },
  {
   "weekday": 2,
   "opening_time": "13:30:00",
   "closing_time": "16:30:00"
  },
  {
   "weekday": 4,
   "opening_time": "09:00:00",
   "closing_time": "12:00:00"
  },
  {
   "weekday": 4,
   "opening_time": "13:30:00",
   "closing_time": "16:30:00"
  }
 ],
 "collection_points": [],
 "city_id": "65501296-24fb-4846-a340-e18537e2c7bb",
 "category_ids": [
  "767eb6ab-da9f-46a8-a313-a322f1cea3c7"
 ]
}'::jsonb);

SELECT public.save_association('f26d9892-d27b-40ba-9234-28190fcbbb1a', '{
 "name": "Restos du Cœur, Nancy Malzéville",
 "slug": "restos-du-coeur-nancy-malzeville",
 "description": null,
 "address": "63 rue de Malzéville",
 "postal_code": "54000",
 "latitude": 48.704718,
 "longitude": 6.183242,
 "phone": "03 83 36 75 71",
 "email": "ad54.nancymalzeville@restosducoeur.org",
 "website": "https://ad54.restosducoeur.org/centres-departementaux/ad54-centre-dactivites-nancy-2/",
 "logo_url": null,
 "status": "published",
 "is_demo": false,
 "verified_at": "2026-12-19T12:00:00Z",
 "distributions": [
  {
   "title": "Aide alimentaire",
   "kind": "parcel",
   "frequency": "weekly",
   "description": null,
   "schedule": "Centre ouvert mardi, jeudi et vendredi, 9h - 12h et 13h30 - 17h",
   "access_conditions": "Inscription au centre, avec vos justificatifs.",
   "registration_url": "https://ad54.restosducoeur.org/centres-departementaux/ad54-centre-dactivites-nancy-2/",
   "products": []
  }
 ],
 "opening_hours": [
  {
   "weekday": 2,
   "opening_time": "09:00:00",
   "closing_time": "12:00:00"
  },
  {
   "weekday": 2,
   "opening_time": "13:30:00",
   "closing_time": "17:00:00"
  },
  {
   "weekday": 4,
   "opening_time": "09:00:00",
   "closing_time": "12:00:00"
  },
  {
   "weekday": 4,
   "opening_time": "13:30:00",
   "closing_time": "17:00:00"
  },
  {
   "weekday": 5,
   "opening_time": "09:00:00",
   "closing_time": "12:00:00"
  },
  {
   "weekday": 5,
   "opening_time": "13:30:00",
   "closing_time": "17:00:00"
  }
 ],
 "collection_points": [],
 "city_id": "65501296-24fb-4846-a340-e18537e2c7bb",
 "category_ids": [
  "767eb6ab-da9f-46a8-a313-a322f1cea3c7"
 ]
}'::jsonb);

SELECT public.save_association('08591007-cd8f-4da8-b094-2eba530937e5', '{
 "name": "Convives",
 "slug": "convives-repas-du-soir",
 "description": "Le déjeuner est payant.",
 "address": "1 rue Maurice Barrès",
 "postal_code": "54000",
 "latitude": 48.692362,
 "longitude": 6.185155,
 "phone": null,
 "email": null,
 "website": "https://www.nancy.fr/services/solidarites/restaurant-solidaire-convives",
 "logo_url": null,
 "status": "published",
 "is_demo": false,
 "verified_at": "2026-12-19T12:00:00Z",
 "distributions": [
  {
   "title": "Repas du soir",
   "kind": "meal",
   "frequency": "weekly",
   "description": null,
   "schedule": "Du lundi au vendredi, 18h30 - 20h30, en hiver, sauf jours fériés",
   "access_conditions": "Personnes en grande précarité, sans réservation.",
   "registration_url": null,
   "products": []
  }
 ],
 "opening_hours": [
  {
   "weekday": 1,
   "opening_time": "18:30:00",
   "closing_time": "20:30:00"
  },
  {
   "weekday": 2,
   "opening_time": "18:30:00",
   "closing_time": "20:30:00"
  },
  {
   "weekday": 3,
   "opening_time": "18:30:00",
   "closing_time": "20:30:00"
  },
  {
   "weekday": 4,
   "opening_time": "18:30:00",
   "closing_time": "20:30:00"
  },
  {
   "weekday": 5,
   "opening_time": "18:30:00",
   "closing_time": "20:30:00"
  }
 ],
 "collection_points": [],
 "city_id": "65501296-24fb-4846-a340-e18537e2c7bb",
 "category_ids": [
  "85a10e99-7434-4573-afd7-027bac5409f8"
 ]
}'::jsonb);

SELECT public.save_association('bef41462-caa6-43b7-8590-81ba2c2a163e', '{
 "name": "Unis et Solidaires",
 "slug": "unis-et-solidaires",
 "description": null,
 "address": "Marché de Vandœuvre, 24 avenue du Charmois, 54500 Vandœuvre-lès-Nancy",
 "postal_code": "54500",
 "latitude": null,
 "longitude": null,
 "phone": null,
 "email": "asso.unisetsolidaires@gmail.com",
 "website": "https://www.facebook.com/p/Unis-Solidaires-100066975258774/",
 "logo_url": null,
 "status": "published",
 "is_demo": false,
 "verified_at": "2026-12-19T12:00:00Z",
 "distributions": [
  {
   "title": "Invendus du marché",
   "kind": "produce",
   "frequency": "biweekly",
   "description": null,
   "schedule": "Un dimanche sur deux",
   "access_conditions": "Contactez l''association pour la date.",
   "registration_url": null,
   "products": []
  }
 ],
 "opening_hours": [],
 "collection_points": [],
 "city_id": "65501296-24fb-4846-a340-e18537e2c7bb",
 "category_ids": [
  "767eb6ab-da9f-46a8-a313-a322f1cea3c7"
 ]
}'::jsonb);

COMMIT;
