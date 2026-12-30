/// Préparer toutes les interfaces avant que Windows ne commence à les réénumérer.
pub(super) fn installer<T>(
    appareils: &[T],
    mut preparer: impl FnMut(&T) -> Result<(), String>,
    mut redemarrer: impl FnMut(&T) -> Result<(), String>,
    avis: &mut Vec<String>,
) -> Result<(), String> {
    let mut prets = Vec::new();
    let mut erreurs = Vec::new();
    for a in appareils {
        match preparer(a) {
            Ok(()) => prets.push(a),
            Err(e) => erreurs.push(e),
        }
    }
    for a in prets {
        if let Err(e) = redemarrer(a) {
            avis.push(format!("Redémarrage du joystick impossible ({e}). Redémarre Windows pour terminer. Si aucun redémarrage système n’est en attente, tu peux aussi débrancher puis rebrancher le joystick."));
        }
    }
    if erreurs.is_empty() { Ok(()) } else { Err(erreurs.join("\r\n")) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn redemarrage_en_attente() {
        let appels = RefCell::new(Vec::new());
        let mut avis = vec![];
        installer(&["042A", "0422"], |&id| {
            appels.borrow_mut().push(("associer", id));
            Ok(())
        }, |&id| {
            appels.borrow_mut().push(("redémarrer", id));
            if id == "042A" { Err(format!("{id}, code 50")) } else { Ok(()) }
        }, &mut avis).unwrap();
        assert_eq!(appels.into_inner(), [
            ("associer", "042A"), ("associer", "0422"),
            ("redémarrer", "042A"), ("redémarrer", "0422"),
        ]);
        assert_eq!(avis.len(), 1);
        assert!(avis[0].contains("042A, code 50"));
        assert!(avis[0].contains("Redémarre Windows"));
    }

    #[test]
    fn echec_association_reste_une_erreur() {
        let mut avis = vec![];
        let mut relances = vec![];
        let r = installer(&[1, 2], |&id| {
            if id == 1 { Err("registre".into()) } else { Ok(()) }
        }, |&id| {
            relances.push(id);
            Ok(())
        }, &mut avis);
        assert_eq!(r, Err("registre".into()));
        assert_eq!(relances, [2]);
        assert!(avis.is_empty());
    }
}
