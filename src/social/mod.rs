// Households, relationships, and claims for Emergent Worlds
// P01.05: Life events, households and claims

use crate::core::EntityId;

/// A household — a group of people living and sharing resources together.
#[derive(Debug, Clone)]
pub struct Household {
    pub id: EntityId,
    pub name: String,
    pub members: Vec<EntityId>,
    pub shared_resources: SharedResources,
    pub created_tick: u64,
    pub settlement_id: Option<EntityId>,
}

/// Resources shared by a household.
#[derive(Debug, Clone, Default)]
pub struct SharedResources {
    pub food: u16,
    pub water: u16,
    pub wood: u16,
    pub tools: u8,
}

impl Household {
    pub fn new(id: EntityId, name: String, created_tick: u64) -> Self {
        Household {
            id,
            name,
            members: Vec::new(),
            shared_resources: SharedResources::default(),
            created_tick,
            settlement_id: None,
        }
    }

    /// Add a member to the household.
    pub fn add_member(&mut self, person_id: EntityId) {
        if !self.members.contains(&person_id) {
            self.members.push(person_id);
        }
    }

    /// Remove a member from the household.
    pub fn remove_member(&mut self, person_id: EntityId) {
        self.members.retain(|&id| id != person_id);
    }

    /// Check if a person is a member.
    pub fn has_member(&self, person_id: EntityId) -> bool {
        self.members.contains(&person_id)
    }

    /// Share resources with a member.
    pub fn share_food(&mut self, person_id: EntityId, amount: u16) -> bool {
        if self.has_member(person_id) && self.shared_resources.food >= amount {
            self.shared_resources.food -= amount;
            true
        } else {
            false
        }
    }
}

/// Relationship type between two people.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RelationshipType {
    Parent,
    Child,
    Sibling,
    Spouse,
    Friend,
    Mentor,
    Apprentice,
    HouseholdMember,
}

/// A relationship between two people.
#[derive(Debug, Clone)]
pub struct Relationship {
    pub from: EntityId,
    pub to: EntityId,
    pub rel_type: RelationshipType,
    pub strength: u8, // 0-100
    pub created_tick: u64,
}

impl Relationship {
    pub fn new(from: EntityId, to: EntityId, rel_type: RelationshipType, created_tick: u64) -> Self {
        Relationship {
            from,
            to,
            rel_type,
            strength: 50,
            created_tick,
        }
    }

    /// Strengthen or weaken the relationship.
    pub fn adjust_strength(&mut self, delta: i16) {
        self.strength = (self.strength as i16 + delta).clamp(0, 100) as u8;
    }
}

/// A claim on a resource or location.
#[derive(Debug, Clone)]
pub struct Claim {
    pub claim_id: u64,
    pub claimant: EntityId,
    pub target_type: ClaimTarget,
    pub target_id: u64,
    pub claim_type: ClaimType,
    pub created_tick: u64,
    pub active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimTarget {
    Tile,
    Structure,
    Resource,
    Person,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimType {
    Ownership,
    Usage,
    Residency,
    Custody,
}

impl Claim {
    pub fn new(
        claim_id: u64,
        claimant: EntityId,
        target_type: ClaimTarget,
        target_id: u64,
        claim_type: ClaimType,
        created_tick: u64,
    ) -> Self {
        Claim {
            claim_id,
            claimant,
            target_type,
            target_id,
            claim_type,
            created_tick,
            active: true,
        }
    }

    /// Release this claim (e.g., on death).
    pub fn release(&mut self) {
        self.active = false;
    }
}

/// Manages households, relationships, and claims.
pub struct SocialRegistry {
    pub households: Vec<Household>,
    pub relationships: Vec<Relationship>,
    pub claims: Vec<Claim>,
    next_household_id: u64,
    next_claim_id: u64,
}

impl SocialRegistry {
    pub fn new() -> Self {
        SocialRegistry {
            households: Vec::new(),
            relationships: Vec::new(),
            claims: Vec::new(),
            next_household_id: 1000,
            next_claim_id: 1,
        }
    }

    /// Create a new household.
    pub fn create_household(&mut self, name: String, created_tick: u64) -> EntityId {
        let id = EntityId::new(self.next_household_id);
        self.next_household_id += 1;
        let household = Household::new(id, name, created_tick);
        self.households.push(household);
        id
    }

    /// Add a person to a household.
    pub fn join_household(&mut self, household_id: EntityId, person_id: EntityId) -> bool {
        if let Some(household) = self.households.iter_mut().find(|h| h.id == household_id) {
            household.add_member(person_id);
            // Create household membership relationship
            for &member in &household.members {
                if member != person_id {
                    self.relationships.push(Relationship::new(
                        person_id,
                        member,
                        RelationshipType::HouseholdMember,
                        0,
                    ));
                }
            }
            true
        } else {
            false
        }
    }

    /// Remove a person from their household.
    pub fn leave_household(&mut self, person_id: EntityId) {
        for household in &mut self.households {
            household.remove_member(person_id);
        }
        // Remove household membership relationships
        self.relationships.retain(|r| {
            !(r.rel_type == RelationshipType::HouseholdMember
                && (r.from == person_id || r.to == person_id))
        });
    }

    /// Create a relationship between two people.
    pub fn create_relationship(
        &mut self,
        from: EntityId,
        to: EntityId,
        rel_type: RelationshipType,
        created_tick: u64,
    ) {
        // Check if relationship already exists
        let exists = self.relationships.iter().any(|r| {
            (r.from == from && r.to == to && r.rel_type == rel_type)
                || (r.from == to && r.to == from && r.rel_type == rel_type)
        });
        if !exists {
            self.relationships
                .push(Relationship::new(from, to, rel_type, created_tick));
        }
    }

    /// Get all relationships for a person.
    pub fn get_relationships(&self, person_id: EntityId) -> Vec<&Relationship> {
        self.relationships
            .iter()
            .filter(|r| r.from == person_id || r.to == person_id)
            .collect()
    }

    /// Create a claim.
    pub fn create_claim(
        &mut self,
        claimant: EntityId,
        target_type: ClaimTarget,
        target_id: u64,
        claim_type: ClaimType,
        created_tick: u64,
    ) -> u64 {
        let claim_id = self.next_claim_id;
        self.next_claim_id += 1;
        self.claims.push(Claim::new(
            claim_id,
            claimant,
            target_type,
            target_id,
            claim_type,
            created_tick,
        ));
        claim_id
    }

    /// Release all claims held by a person (e.g., on death).
    pub fn release_claims(&mut self, person_id: EntityId) {
        for claim in &mut self.claims {
            if claim.claimant == person_id {
                claim.release();
            }
        }
    }

    /// Get active claims for a person.
    pub fn get_claims(&self, person_id: EntityId) -> Vec<&Claim> {
        self.claims
            .iter()
            .filter(|c| c.claimant == person_id && c.active)
            .collect()
    }

    /// Handle a death event — release claims, remove from household.
    pub fn handle_death(&mut self, person_id: EntityId) {
        self.release_claims(person_id);
        self.leave_household(person_id);
    }

    /// Find a person's household.
    pub fn get_household(&self, person_id: EntityId) -> Option<&Household> {
        self.households
            .iter()
            .find(|h| h.has_member(person_id))
    }

    /// Find a person's household mutably.
    pub fn get_household_mut(&mut self, person_id: EntityId) -> Option<&mut Household> {
        self.households
            .iter_mut()
            .find(|h| h.has_member(person_id))
    }
}

impl Default for SocialRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_household_creation() {
        let mut registry = SocialRegistry::new();
        let hid = registry.create_household("Smith Family".to_string(), 0);
        assert_eq!(registry.households.len(), 1);
        assert_eq!(registry.households[0].name, "Smith Family");
        assert_eq!(registry.households[0].id, hid);
    }

    #[test]
    fn test_household_membership() {
        let mut registry = SocialRegistry::new();
        let hid = registry.create_household("Test Household".to_string(), 0);
        let pid = EntityId::new(1);

        assert!(registry.join_household(hid, pid));
        assert!(registry.households[0].has_member(pid));
    }

    #[test]
    fn test_relationship_creation() {
        let mut registry = SocialRegistry::new();
        let p1 = EntityId::new(1);
        let p2 = EntityId::new(2);

        registry.create_relationship(p1, p2, RelationshipType::Friend, 0);
        assert_eq!(registry.relationships.len(), 1);
        assert_eq!(registry.relationships[0].from, p1);
        assert_eq!(registry.relationships[0].to, p2);
    }

    #[test]
    fn test_claim_creation_and_release() {
        let mut registry = SocialRegistry::new();
        let pid = EntityId::new(1);

        let claim_id = registry.create_claim(
            pid,
            ClaimTarget::Tile,
            42,
            ClaimType::Ownership,
            0,
        );
        assert_eq!(registry.claims.len(), 1);
        assert!(registry.claims[0].active);

        registry.release_claims(pid);
        assert!(!registry.claims[0].active);
    }

    #[test]
    fn test_death_releases_claims_and_household() {
        let mut registry = SocialRegistry::new();
        let hid = registry.create_household("Test".to_string(), 0);
        let pid = EntityId::new(1);

        registry.join_household(hid, pid);
        registry.create_claim(pid, ClaimTarget::Tile, 42, ClaimType::Ownership, 0);

        assert!(registry.households[0].has_member(pid));
        assert!(registry.claims[0].active);

        registry.handle_death(pid);

        assert!(!registry.households[0].has_member(pid));
        assert!(!registry.claims[0].active);
    }

    #[test]
    fn test_get_relationships() {
        let mut registry = SocialRegistry::new();
        let p1 = EntityId::new(1);
        let p2 = EntityId::new(2);
        let p3 = EntityId::new(3);

        registry.create_relationship(p1, p2, RelationshipType::Friend, 0);
        registry.create_relationship(p1, p3, RelationshipType::Spouse, 0);
        registry.create_relationship(p2, p3, RelationshipType::Sibling, 0);

        let p1_rels = registry.get_relationships(p1);
        assert_eq!(p1_rels.len(), 2);
    }
}
