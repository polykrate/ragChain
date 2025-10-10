//! Tests diagnostiques pour identifier les problèmes de slashing dans le pallet RAG

use crate::{mock::*, Error, Event};
use frame_support::{assert_ok, assert_noop, traits::{ReservableCurrency, Currency}, BoundedVec, traits::ConstU32};

fn create_test_instruction_cid() -> [u8; 36] {
	[1u8; 36]
}

fn create_test_resource_cid() -> [u8; 36] {
	[2u8; 36]
}

fn create_test_schema_cid() -> [u8; 36] {
	[3u8; 36]
}

fn create_test_steps() -> BoundedVec<[u8; 32], ConstU32<64>> {
	BoundedVec::new()
}

fn create_test_name() -> BoundedVec<u8, ConstU32<50>> {
	BoundedVec::try_from(b"Test RAG Entry".to_vec()).unwrap()
}

fn create_test_description() -> BoundedVec<u8, ConstU32<300>> {
	BoundedVec::try_from(b"Test description.".to_vec()).unwrap()
}

fn create_test_tag(content: &[u8]) -> BoundedVec<u8, ConstU32<15>> {
	BoundedVec::try_from(content.to_vec()).unwrap()
}

/// TEST 1: Vérifier que ensure_root fonctionne correctement
#[test]
fn diagnostic_test_1_ensure_root_protection() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let publisher = 1u64;
		let attacker = 2u64;
		
		// Créer une metadata
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(publisher),
			create_test_instruction_cid(),
			create_test_resource_cid(),
			create_test_schema_cid(),
			create_test_steps(),
			create_test_name(),
			create_test_description(),
			BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap(),
			None,
		));

		let metadata_hash = Rag::calculate_metadata_hash(
			&create_test_instruction_cid(),
			&create_test_resource_cid(),
			&create_test_schema_cid(),
			&create_test_steps()
		);

		println!("TEST 1 - Vérification ensure_root:");
		
		// Test 1a: Un utilisateur normal ne peut PAS slasher
		let result = Rag::slash_metadata(RuntimeOrigin::signed(attacker), metadata_hash);
		println!("  1a. Utilisateur normal essaie de slasher: {:?}", result);
		assert!(result.is_err(), "ÉCHEC: Un utilisateur normal PEUT slasher!");
		
		// Test 1b: Le publisher lui-même ne peut PAS slasher
		let result = Rag::slash_metadata(RuntimeOrigin::signed(publisher), metadata_hash);
		println!("  1b. Publisher essaie de slasher: {:?}", result);
		assert!(result.is_err(), "ÉCHEC: Le publisher PEUT slasher!");
		
		// Test 1c: Seulement root peut slasher
		let result = Rag::slash_metadata(RuntimeOrigin::root(), metadata_hash);
		println!("  1c. Root essaie de slasher: {:?}", result);
		assert!(result.is_ok(), "ÉCHEC: Root NE PEUT PAS slasher!");
		
		println!("  ✅ TEST 1 RÉUSSI: ensure_root fonctionne correctement\n");
	});
}

/// TEST 2: Vérifier le transfert des fonds réservés
#[test]
fn diagnostic_test_2_reserved_balance_transfer() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let publisher = 1u64;
		let treasury = 1000u64; // TreasuryAccount défini dans mock
		
		println!("TEST 2 - Vérification du transfert des fonds réservés:");
		
		// État initial
		let initial_free = MockCurrency::free_balance(&publisher);
		let initial_reserved = MockCurrency::reserved_balance(&publisher);
		let initial_treasury = MockCurrency::free_balance(&treasury);
		println!("  État initial du publisher:");
		println!("    - free_balance: {}", initial_free);
		println!("    - reserved_balance: {}", initial_reserved);
		println!("  État initial du treasury:");
		println!("    - free_balance: {}", initial_treasury);
		
		// Créer une metadata (devrait réserver 100 tokens)
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(publisher),
			create_test_instruction_cid(),
			create_test_resource_cid(),
			create_test_schema_cid(),
			create_test_steps(),
			create_test_name(),
			create_test_description(),
			BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap(),
			None,
		));

		let after_store_free = MockCurrency::free_balance(&publisher);
		let after_store_reserved = MockCurrency::reserved_balance(&publisher);
		println!("\n  Après store_metadata:");
		println!("    - free_balance: {}", after_store_free);
		println!("    - reserved_balance: {}", after_store_reserved);
		println!("    - Différence reserved: {} (attendu: 100)", after_store_reserved - initial_reserved);
		
		assert_eq!(after_store_reserved - initial_reserved, 100, 
			"ÉCHEC: La réservation n'a pas réservé 100 tokens!");

		let metadata_hash = Rag::calculate_metadata_hash(
			&create_test_instruction_cid(),
			&create_test_resource_cid(),
			&create_test_schema_cid(),
			&create_test_steps()
		);

		// Slasher avec root
		println!("\n  Execution du slash...");
		assert_ok!(Rag::slash_metadata(RuntimeOrigin::root(), metadata_hash));

		let after_slash_free = MockCurrency::free_balance(&publisher);
		let after_slash_reserved = MockCurrency::reserved_balance(&publisher);
		let after_slash_treasury = MockCurrency::free_balance(&treasury);
		
		println!("\n  Après slash_metadata:");
		println!("    Publisher:");
		println!("      - free_balance: {}", after_slash_free);
		println!("      - reserved_balance: {}", after_slash_reserved);
		println!("    Treasury:");
		println!("      - free_balance: {}", after_slash_treasury);
		println!("      - Différence: {} (attendu: 100)", after_slash_treasury - initial_treasury);
		
		// Vérifications
		if after_slash_reserved != 0 {
			println!("  ❌ PROBLÈME 1: Les fonds réservés n'ont pas été complètement transférés!");
			println!("     Reserved restant: {}", after_slash_reserved);
		}
		
		if after_slash_treasury - initial_treasury != 100 {
			println!("  ❌ PROBLÈME 2: Le treasury n'a pas reçu 100 tokens!");
			println!("     Reçu: {}", after_slash_treasury - initial_treasury);
		}
		
		if after_slash_reserved == 0 && after_slash_treasury - initial_treasury == 100 {
			println!("  ✅ TEST 2 RÉUSSI: Transfert correct des fonds\n");
		}
	});
}

/// TEST 3: Vérifier la suppression du metadata après slash
#[test]
fn diagnostic_test_3_metadata_removal() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let publisher = 1u64;
		
		println!("TEST 3 - Vérification de la suppression du metadata:");
		
		// Créer une metadata
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(publisher),
			create_test_instruction_cid(),
			create_test_resource_cid(),
			create_test_schema_cid(),
			create_test_steps(),
			create_test_name(),
			create_test_description(),
			BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap(),
			None,
		));

		let metadata_hash = Rag::calculate_metadata_hash(
			&create_test_instruction_cid(),
			&create_test_resource_cid(),
			&create_test_schema_cid(),
			&create_test_steps()
		);

		// Vérifier que le metadata existe
		let before_slash = Rag::rag_metadata(&metadata_hash);
		println!("  Avant slash - Metadata existe: {}", before_slash.is_some());
		assert!(before_slash.is_some(), "ÉCHEC: Metadata n'existe pas après store!");

		// Slasher
		assert_ok!(Rag::slash_metadata(RuntimeOrigin::root(), metadata_hash));

		// Vérifier que le metadata a été supprimé
		let after_slash = Rag::rag_metadata(&metadata_hash);
		println!("  Après slash - Metadata existe: {}", after_slash.is_some());
		
		if after_slash.is_some() {
			println!("  ❌ PROBLÈME: Le metadata n'a pas été supprimé!");
		} else {
			println!("  ✅ TEST 3 RÉUSSI: Metadata correctement supprimé\n");
		}
		
		assert!(after_slash.is_none(), "ÉCHEC: Metadata existe toujours après slash!");
	});
}

/// TEST 4: Vérifier l'événement émis
#[test]
fn diagnostic_test_4_event_emission() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let publisher = 1u64;
		
		println!("TEST 4 - Vérification de l'événement MetadataSlashed:");
		
		// Créer une metadata
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(publisher),
			create_test_instruction_cid(),
			create_test_resource_cid(),
			create_test_schema_cid(),
			create_test_steps(),
			create_test_name(),
			create_test_description(),
			BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap(),
			None,
		));

		let metadata_hash = Rag::calculate_metadata_hash(
			&create_test_instruction_cid(),
			&create_test_resource_cid(),
			&create_test_schema_cid(),
			&create_test_steps()
		);

		// Slasher
		assert_ok!(Rag::slash_metadata(RuntimeOrigin::root(), metadata_hash));

		// Vérifier l'événement
		let events = frame_system::Pallet::<Test>::events();
		let last_event = &events[events.len() - 1];
		
		println!("  Dernier événement: {:?}", last_event);
		
		match &last_event.event {
			RuntimeEvent::Rag(Event::MetadataSlashed { 
				metadata_hash: hash, 
				publisher: pub_id, 
				slashed_amount: amount 
			}) => {
				println!("  Event MetadataSlashed détecté:");
				println!("    - metadata_hash correct: {}", hash == &metadata_hash);
				println!("    - publisher correct: {}", pub_id == &publisher);
				println!("    - slashed_amount: {}", amount);
				
				if amount != &100 {
					println!("  ❌ PROBLÈME: slashed_amount devrait être 100, mais est {}", amount);
				} else {
					println!("  ✅ TEST 4 RÉUSSI: Événement correct\n");
				}
			},
			_ => {
				println!("  ❌ PROBLÈME: L'événement n'est pas MetadataSlashed!");
				panic!("Mauvais événement émis");
			}
		}
	});
}

/// TEST 5: Tester le slash sur metadata inexistant
#[test]
fn diagnostic_test_5_slash_nonexistent() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		println!("TEST 5 - Slash sur metadata inexistant:");
		
		let fake_hash = [99u8; 32];
		
		let result = Rag::slash_metadata(RuntimeOrigin::root(), fake_hash);
		println!("  Résultat: {:?}", result);
		
		match result {
			Err(_) => println!("  ✅ TEST 5 RÉUSSI: Erreur correctement retournée\n"),
			Ok(_) => {
				println!("  ❌ PROBLÈME: Slash réussi sur metadata inexistant!");
				panic!("Ne devrait pas réussir!");
			}
		}
		
		assert_noop!(
			Rag::slash_metadata(RuntimeOrigin::root(), fake_hash),
			Error::<Test>::MetadataNotFound
		);
	});
}

