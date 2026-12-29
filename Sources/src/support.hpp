// Quitter - lien facultatif de soutien choisi à la compilation
// Date : 29/12/2026
#pragma once
#include <QRegularExpression>
#include <QString>

namespace Support {
// Réserver cette valeur au profil public vérifié de l'auteur.
// La valeur vide supprime entièrement le lien de la fenêtre À propos.
inline constexpr char profile[] = "";

inline bool accepts(const QString &url) {
  static const QRegularExpression allowed(QStringLiteral(
      R"(\Ahttps://(?:github\.com/sponsors/[a-zA-Z0-9][a-zA-Z0-9-]{0,38}|paypal\.me/[a-zA-Z0-9]{3,20})\z)"));
  return allowed.match(url).hasMatch();
}
} // namespace Support
