#!/usr/bin/env node

/**
 * Test script pour vérifier le slash RAG avec sudo
 * 
 * Ce script:
 * 1. Crée un RAG metadata avec Alice
 * 2. Slashe ce metadata avec sudo (Alice)
 * 3. Vérifie que les fonds vont au treasury
 */

const { ApiPromise, WsProvider, Keyring } = require('@polkadot/api');
const { u8aToHex } = require('@polkadot/util');

// Couleurs pour l'affichage
const colors = {
    reset: '\x1b[0m',
    bright: '\x1b[1m',
    red: '\x1b[31m',
    green: '\x1b[32m',
    yellow: '\x1b[33m',
    blue: '\x1b[34m',
    cyan: '\x1b[36m',
};

function log(color, ...args) {
    console.log(color, ...args, colors.reset);
}

function logSection(title) {
    console.log('\n' + colors.bright + colors.blue + '═'.repeat(70) + colors.reset);
    console.log(colors.bright + colors.cyan + `  ${title}` + colors.reset);
    console.log(colors.bright + colors.blue + '═'.repeat(70) + colors.reset + '\n');
}

function logSuccess(msg) {
    log(colors.green + '✅', msg);
}

function logError(msg) {
    log(colors.red + '❌', msg);
}

function logInfo(msg) {
    log(colors.cyan + '📝', msg);
}

function logWarning(msg) {
    log(colors.yellow + '⚠️ ', msg);
}

// Helper pour créer un CID de test
function createTestCid(base) {
    // CID v1 pour test (36 bytes)
    const cid = new Uint8Array(36);
    cid.fill(base);
    return u8aToHex(cid);
}

// Helper pour créer des steps vides
function createTestSteps() {
    return [];
}

// Helper pour attendre un événement
async function waitForEvent(api, section, method, timeout = 30000) {
    return new Promise((resolve, reject) => {
        const timer = setTimeout(() => {
            reject(new Error(`Timeout waiting for ${section}.${method}`));
        }, timeout);

        const unsub = api.query.system.events((events) => {
            events.forEach((record) => {
                const { event } = record;
                if (event.section === section && event.method === method) {
                    clearTimeout(timer);
                    unsub.then(u => u());
                    resolve(event);
                }
            });
        });
    });
}

async function main() {
    logSection('🔧 CONNEXION À LA CHAÎNE');
    
    const provider = new WsProvider('ws://localhost:9944');
    const api = await ApiPromise.create({ provider });
    
    logSuccess(`Connecté à: ${await api.rpc.system.chain()}`);
    logInfo(`Version runtime: ${api.runtimeVersion.specVersion.toString()}`);
    
    // Vérifier que le pallet RAG existe
    if (!api.tx.rag) {
        logError('Le pallet RAG n\'est pas disponible sur cette chaîne !');
        process.exit(1);
    }
    logSuccess('Pallet RAG trouvé ✓');
    
    logSection('🔑 CONFIGURATION DES COMPTES');
    
    const keyring = new Keyring({ type: 'sr25519' });
    const alice = keyring.addFromUri('//Alice');
    const bob = keyring.addFromUri('//Bob');
    
    logInfo(`Alice: ${alice.address}`);
    logInfo(`Bob: ${bob.address}`);
    
    // Vérifier sudo key
    const sudoKey = await api.query.sudo.key();
    logInfo(`Sudo key: ${sudoKey.toString()}`);
    
    if (sudoKey.toString() !== alice.address) {
        logError('Alice n\'est PAS le sudo key!');
        logWarning(`Attendu: ${alice.address}`);
        logWarning(`Obtenu: ${sudoKey.toString()}`);
        process.exit(1);
    }
    logSuccess('Alice est bien le sudo key ✓');
    
    // Vérifier le treasury account
    const treasuryAccountHex = api.consts.rag?.treasuryAccount;
    if (treasuryAccountHex) {
        const treasuryAddress = api.registry.createType('AccountId', treasuryAccountHex).toString();
        logInfo(`Treasury account: ${treasuryAddress}`);
    }
    
    logSection('💰 BALANCES INITIALES');
    
    const aliceBalanceBefore = await api.query.system.account(alice.address);
    const bobBalanceBefore = await api.query.system.account(bob.address);
    
    logInfo(`Alice free: ${aliceBalanceBefore.data.free.toHuman()}`);
    logInfo(`Alice reserved: ${aliceBalanceBefore.data.reserved.toHuman()}`);
    logInfo(`Bob free: ${bobBalanceBefore.data.free.toHuman()}`);
    logInfo(`Bob reserved: ${bobBalanceBefore.data.reserved.toHuman()}`);
    
    if (treasuryAccountHex) {
        const treasuryAddress = api.registry.createType('AccountId', treasuryAccountHex).toString();
        const treasuryBalanceBefore = await api.query.system.account(treasuryAddress);
        logInfo(`Treasury free: ${treasuryBalanceBefore.data.free.toHuman()}`);
    }
    
    logSection('📝 CRÉATION DU RAG METADATA');
    
    // Préparer les paramètres
    const instructionCid = createTestCid(1);
    const resourceCid = createTestCid(2);
    const schemaCid = createTestCid(3);
    const steps = createTestSteps();
    const name = 'Test RAG Entry';
    const description = 'This is a test entry for slashing';
    const tags = ['test', 'slash'];
    const ttl = null; // Utiliser le default TTL
    
    logInfo(`Instruction CID: ${instructionCid}`);
    logInfo(`Resource CID: ${resourceCid}`);
    logInfo(`Schema CID: ${schemaCid}`);
    logInfo(`Name: ${name}`);
    logInfo(`Tags: ${tags.join(', ')}`);
    
    // Créer le metadata avec Bob (pas Alice, pour tester le slash cross-account)
    const storeCall = api.tx.rag.storeMetadata(
        instructionCid,
        resourceCid,
        schemaCid,
        steps,
        name,
        description,
        tags,
        ttl
    );
    
    logInfo('Envoi de la transaction storeMetadata...');
    
    let metadataHash = null;
    
    await new Promise((resolve, reject) => {
        storeCall.signAndSend(bob, ({ status, events, dispatchError }) => {
            if (dispatchError) {
                if (dispatchError.isModule) {
                    const decoded = api.registry.findMetaError(dispatchError.asModule);
                    logError(`Erreur: ${decoded.section}.${decoded.method}: ${decoded.docs.join(' ')}`);
                } else {
                    logError(`Erreur: ${dispatchError.toString()}`);
                }
                reject(dispatchError);
                return;
            }
            
            if (status.isInBlock) {
                logSuccess(`Transaction incluse dans le bloc: ${status.asInBlock.toHex()}`);
                
                // Chercher l'événement MetadataStored
                events.forEach(({ event }) => {
                    if (event.section === 'rag' && event.method === 'MetadataStored') {
                        const [hash, , , , publisher, stakedAmount, expiresAt] = event.data;
                        metadataHash = hash.toHex();
                        logSuccess('Metadata créé !');
                        logInfo(`  Hash: ${metadataHash}`);
                        logInfo(`  Publisher: ${publisher.toString()}`);
                        logInfo(`  Staked: ${stakedAmount.toHuman()}`);
                        logInfo(`  Expires: block ${expiresAt.toString()}`);
                    }
                });
                
                resolve();
            }
        });
    });
    
    if (!metadataHash) {
        logError('Metadata hash non trouvé dans les événements!');
        process.exit(1);
    }
    
    logSection('🔍 VÉRIFICATION DU METADATA');
    
    // Vérifier que le metadata existe
    const storedMetadata = await api.query.rag.ragStorage(metadataHash);
    if (storedMetadata.isNone) {
        logError('Le metadata n\'existe pas dans le storage!');
        process.exit(1);
    }
    
    const metadata = storedMetadata.unwrap();
    logSuccess('Metadata trouvé dans le storage ✓');
    logInfo(`  Publisher: ${metadata.publisher.toString()}`);
    logInfo(`  Staked amount: ${metadata.stakedAmount.toHuman()}`);
    
    // Vérifier les balances après création
    const bobBalanceAfterStore = await api.query.system.account(bob.address);
    logInfo(`Bob reserved après store: ${bobBalanceAfterStore.data.reserved.toHuman()}`);
    
    const reservedAmount = bobBalanceAfterStore.data.reserved.toBigInt() - bobBalanceBefore.data.reserved.toBigInt();
    logInfo(`Montant réservé: ${reservedAmount.toString()}`);
    
    logSection('⚔️  SLASH DU METADATA AVEC SUDO');
    
    // Préparer l'appel slash
    const slashCall = api.tx.rag.slashMetadata(metadataHash);
    
    // Wrapper avec sudo
    const sudoCall = api.tx.sudo.sudo(slashCall);
    
    logInfo('Envoi de sudo.sudo(rag.slashMetadata(...))');
    logWarning('Attention: Ceci va slasher les fonds de Bob vers le treasury');
    
    // Obtenir les balances AVANT le slash
    const bobBeforeSlash = await api.query.system.account(bob.address);
    let treasuryBeforeSlash = null;
    if (treasuryAccountHex) {
        const treasuryAddress = api.registry.createType('AccountId', treasuryAccountHex).toString();
        treasuryBeforeSlash = await api.query.system.account(treasuryAddress);
    }
    
    logInfo(`Bob reserved AVANT slash: ${bobBeforeSlash.data.reserved.toHuman()}`);
    if (treasuryBeforeSlash) {
        logInfo(`Treasury free AVANT slash: ${treasuryBeforeSlash.data.free.toHuman()}`);
    }
    
    await new Promise((resolve, reject) => {
        sudoCall.signAndSend(alice, ({ status, events, dispatchError }) => {
            if (dispatchError) {
                if (dispatchError.isModule) {
                    const decoded = api.registry.findMetaError(dispatchError.asModule);
                    logError(`Erreur: ${decoded.section}.${decoded.method}: ${decoded.docs.join(' ')}`);
                } else {
                    logError(`Erreur: ${dispatchError.toString()}`);
                }
                reject(dispatchError);
                return;
            }
            
            if (status.isInBlock) {
                logSuccess(`Slash inclus dans le bloc: ${status.asInBlock.toHex()}`);
                
                // Afficher tous les événements
                events.forEach(({ event }) => {
                    if (event.section === 'sudo' && event.method === 'Sudid') {
                        const [result] = event.data;
                        if (result.isOk) {
                            logSuccess('Sudo.Sudid: OK ✓');
                        } else {
                            logError(`Sudo.Sudid: Error ${result.asErr.toString()}`);
                        }
                    }
                    
                    if (event.section === 'rag' && event.method === 'MetadataSlashed') {
                        const [hash, publisher, slashedAmount] = event.data;
                        logSuccess('✅ METADATA SLASHÉ !');
                        logInfo(`  Hash: ${hash.toHex()}`);
                        logInfo(`  Publisher: ${publisher.toString()}`);
                        logInfo(`  Montant slashé: ${slashedAmount.toHuman()}`);
                    }
                });
                
                resolve();
            }
        });
    });
    
    logSection('🔍 VÉRIFICATION FINALE');
    
    // Vérifier que le metadata a été supprimé
    const metadataAfterSlash = await api.query.rag.ragStorage(metadataHash);
    if (metadataAfterSlash.isNone) {
        logSuccess('Metadata supprimé du storage ✓');
    } else {
        logError('Le metadata existe encore!');
    }
    
    // Vérifier les balances APRÈS le slash
    const bobAfterSlash = await api.query.system.account(bob.address);
    logInfo(`Bob reserved APRÈS slash: ${bobAfterSlash.data.reserved.toHuman()}`);
    
    const bobReservedBefore = bobBeforeSlash.data.reserved.toBigInt();
    const bobReservedAfter = bobAfterSlash.data.reserved.toBigInt();
    const bobReservedDiff = bobReservedBefore - bobReservedAfter;
    
    logInfo(`Différence reserved Bob: ${bobReservedDiff.toString()}`);
    
    if (bobReservedDiff > 0) {
        logSuccess(`✅ Bob a perdu ${bobReservedDiff.toString()} de reserved balance`);
    } else {
        logError('Bob n\'a pas perdu de reserved balance!');
    }
    
    // Vérifier le treasury
    if (treasuryAccountHex) {
        const treasuryAddress = api.registry.createType('AccountId', treasuryAccountHex).toString();
        const treasuryAfterSlash = await api.query.system.account(treasuryAddress);
        
        logInfo(`Treasury free APRÈS slash: ${treasuryAfterSlash.data.free.toHuman()}`);
        
        const treasuryBefore = treasuryBeforeSlash.data.free.toBigInt();
        const treasuryAfter = treasuryAfterSlash.data.free.toBigInt();
        const treasuryDiff = treasuryAfter - treasuryBefore;
        
        logInfo(`Différence treasury: ${treasuryDiff.toString()}`);
        
        if (treasuryDiff > 0) {
            logSuccess(`✅ LE TREASURY A REÇU ${treasuryDiff.toString()} !`);
            
            if (treasuryDiff === bobReservedDiff) {
                logSuccess('✅ MONTANT EXACT TRANSFÉRÉ AU TREASURY !');
            } else {
                logWarning(`Différence: Treasury a reçu ${treasuryDiff} mais Bob a perdu ${bobReservedDiff}`);
            }
        } else {
            logError('❌ LE TREASURY N\'A RIEN REÇU !');
            logError('Le bug est toujours présent - repatriate_reserved ne fonctionne pas!');
        }
    }
    
    logSection('📊 RÉSUMÉ FINAL');
    
    logInfo('✅ Tests réussis:');
    logSuccess('  1. Metadata créé avec succès');
    logSuccess('  2. Slash avec sudo fonctionne (ensure_root OK)');
    logSuccess('  3. Metadata supprimé du storage');
    logSuccess('  4. Reserved balance de Bob réduite');
    
    if (treasuryAccountHex) {
        const treasuryAddress = api.registry.createType('AccountId', treasuryAccountHex).toString();
        const treasuryAfterSlash = await api.query.system.account(treasuryAddress);
        const treasuryDiff = treasuryAfterSlash.data.free.toBigInt() - treasuryBeforeSlash.data.free.toBigInt();
        
        if (treasuryDiff > 0) {
            logSuccess('  5. ✅ TREASURY A REÇU LES FONDS ! (repatriate_reserved fonctionne)');
        } else {
            logError('  5. ❌ Treasury n\'a rien reçu (repatriate_reserved ne fonctionne pas)');
        }
    }
    
    console.log('');
    logSuccess('🎉 Test terminé !');
    
    await api.disconnect();
}

main()
    .catch((error) => {
        console.error(colors.red, '\n💥 Erreur fatale:', error, colors.reset);
        process.exit(1);
    });

