use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use rand::RngCore;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::fs;
use tauri::Manager;

// Derive a 256-bit encryption key from machine UID
fn get_encryption_key() -> Result<[u8; 32], String> {
    let machine_id = machine_uid::get().map_err(|e| {
        format!("Failed to get machine UID: {}. This is required for secure key storage.", e)
    })?;
    
    // Use SHA-256 to derive a 32-byte key from machine UID
    let mut hasher = Sha256::new();
    hasher.update(b"grocery-store-pos-v1:");
    hasher.update(machine_id.as_bytes());
    let result = hasher.finalize();
    
    let mut key = [0u8; 32];
    key.copy_from_slice(&result);
    Ok(key)
}

// Encrypt data using AES-256-GCM
fn encrypt_data(plaintext: &str) -> Result<Vec<u8>, String> {
    let key_bytes = get_encryption_key()?;
    let cipher = Aes256Gcm::new_from_slice(&key_bytes)
        .map_err(|e| format!("Failed to create cipher: {}", e))?;
    
    // Generate random nonce (12 bytes for GCM)
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    
    // Encrypt
    let ciphertext = cipher.encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| format!("Encryption failed: {}", e))?;
    
    // Prepend nonce to ciphertext (nonce is not secret)
    let mut result = nonce_bytes.to_vec();
    result.extend_from_slice(&ciphertext);
    Ok(result)
}

// Decrypt data using AES-256-GCM
fn decrypt_data(encrypted: &[u8]) -> Result<String, String> {
    if encrypted.len() < 12 {
        return Err("Invalid encrypted data: too short".to_string());
    }
    
    let key_bytes = get_encryption_key()?;
    let cipher = Aes256Gcm::new_from_slice(&key_bytes)
        .map_err(|e| format!("Failed to create cipher: {}", e))?;
    
    // Extract nonce (first 12 bytes)
    let nonce = Nonce::from_slice(&encrypted[..12]);
    let ciphertext = &encrypted[12..];
    
    // Decrypt
    let plaintext = cipher.decrypt(nonce, ciphertext)
        .map_err(|e| format!("Decryption failed: {}. Key file may be corrupted.", e))?;
    
    String::from_utf8(plaintext)
        .map_err(|e| format!("Invalid UTF-8 in decrypted data: {}", e))
}

#[tauri::command]
async fn init_database(app: tauri::AppHandle) -> Result<String, String> {
    let app_data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    
    if !app_data_dir.exists() {
        fs::create_dir_all(&app_data_dir).map_err(|e| e.to_string())?;
    }
    
    let db_path = app_data_dir.join("store.db");
    let db_exists = db_path.exists();

    let key_file_path = app_data_dir.join(".key.enc");
    
    let key = if key_file_path.exists() {
        let encrypted_data = fs::read(&key_file_path)
            .map_err(|e| format!("Failed to read key file: {}", e))?;
        decrypt_data(&encrypted_data)?
    } else {
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        let new_key = hex::encode(bytes);
        
        let encrypted_data = encrypt_data(&new_key)?;
        fs::write(&key_file_path, &encrypted_data)
            .map_err(|e| format!("Failed to save key file: {}", e))?;
        
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&key_file_path).map_err(|e| e.to_string())?.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&key_file_path, perms).map_err(|e| e.to_string())?;
        }
        
        new_key
    };

    let cipher_key = format!("x'{}'", key);
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    
    conn.execute_batch(&format!("PRAGMA key = \"{}\";", cipher_key))
        .map_err(|e| format!("Failed to set encryption key: {}", e))?;

    if !db_exists {
        let schema = include_str!("db/schema.sql");
        conn.execute_batch(schema)
            .map_err(|e| format!("Failed to create schema: {}", e))?;
        Ok("Database created successfully".to_string())
    } else {
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get::<_, i32>(0))
            .map_err(|e| format!("Failed to decrypt/read database: {}", e))?;
        Ok("Database opened successfully".to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![init_database])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
