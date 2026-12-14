//! Directorio fijo de participantes del amigo secreto (sin relación de regalos).

/// Identificador estable de un participante.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ParticipantId(pub &'static str);

impl ParticipantId {
    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

/// Grupo al que pertenece un participante.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    /// Juega el amigo secreto y también recibe.
    Plays,
    /// Solo recibe regalos ("los peques").
    ReceivesOnly,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Participant {
    pub id: ParticipantId,
    pub name: &'static str,
    pub group: Group,
}

const fn p(id: &'static str, name: &'static str, group: Group) -> Participant {
    Participant {
        id: ParticipantId(id),
        name,
        group,
    }
}

/// Lista fija: 21 que juegan y 5 que solo reciben. Orden alfabético por nombre dentro de cada grupo.
pub static DIRECTORY: &[Participant] = &[
    p("andy", "Andy", Group::Plays),
    p("anghello", "Anghello", Group::Plays),
    p("benji", "Benji", Group::Plays),
    p("charito", "Charito", Group::Plays),
    p("chris", "Chris", Group::Plays),
    p("fergie", "Fergie", Group::Plays),
    p("franz", "Franz", Group::Plays),
    p("harry", "Harry", Group::Plays),
    p("javier-javicho", "Javier (Javicho)", Group::Plays),
    p("juan-miguel", "Juan Miguel", Group::Plays),
    p("leli", "Leli", Group::Plays),
    p("maki", "Maki", Group::Plays),
    p("natty", "Natty", Group::Plays),
    p("pedro-pelitos", "Pedro (Pelitos)", Group::Plays),
    p("shirley", "Shirley", Group::Plays),
    p("sr-fernando", "Sr. Fernando", Group::Plays),
    p("sr-pedro", "Sr. Pedro", Group::Plays),
    p("sr-rodolfo", "Sr. Rodolfo", Group::Plays),
    p("sra-esther", "Sra. Esther", Group::Plays),
    p("sra-gulnara", "Sra. Gulnara", Group::Plays),
    p("sra-keiko", "Sra. Keiko", Group::Plays),
    p("almendra", "Almendra", Group::ReceivesOnly),
    p("gabriela", "Gabriela", Group::ReceivesOnly),
    p("italo", "Italo", Group::ReceivesOnly),
    p("macarena", "Macarena", Group::ReceivesOnly),
    p("raizza", "Raizza", Group::ReceivesOnly),
];

/// Busca un participante por su id.
pub fn find(id: &str) -> Option<&'static Participant> {
    DIRECTORY.iter().find(|p| p.id.as_str() == id)
}

/// Participantes de un grupo, en el orden del directorio.
pub fn by_group(group: Group) -> impl Iterator<Item = &'static Participant> {
    DIRECTORY.iter().filter(move |p| p.group == group)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn directory_has_21_players_and_5_receivers() {
        assert_eq!(by_group(Group::Plays).count(), 21);
        assert_eq!(by_group(Group::ReceivesOnly).count(), 5);
    }

    #[test]
    fn ids_are_unique() {
        let ids: HashSet<&str> = DIRECTORY.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids.len(), 26);
    }

    #[test]
    fn find_by_id() {
        assert_eq!(find("javier-javicho").unwrap().name, "Javier (Javicho)");
        assert!(find("nadie").is_none());
    }

    #[test]
    fn groups_are_sorted_by_name() {
        for group in [Group::Plays, Group::ReceivesOnly] {
            let names: Vec<&str> = by_group(group).map(|p| p.name).collect();
            let mut sorted = names.clone();
            sorted.sort();
            assert_eq!(names, sorted);
        }
    }
}
