package dev.freelink.freelink

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.KeyStore
import java.security.UnrecoverableKeyException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

class AndroidCredentialCipher {
    companion object {
        const val KEY_ALIAS = "FreeLink/credentials/aes-gcm/v1"
        private val keyLock = Any()
    }

    fun encrypt(identity: ByteArray, plaintext: ByteArray): ByteArray {
        require(identity.size == 32)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key(create = true))
        cipher.updateAAD(byteArrayOf(1) + identity)
        return CredentialEnvelope.encode(cipher.iv, cipher.doFinal(plaintext))
    }

    fun decrypt(identity: ByteArray, blob: ByteArray): ByteArray {
        require(identity.size == 32)
        val envelope = CredentialEnvelope.decode(blob)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key(create = false), GCMParameterSpec(128, envelope.iv))
        cipher.updateAAD(byteArrayOf(1) + identity)
        return cipher.doFinal(envelope.ciphertext)
    }

    private fun key(create: Boolean): SecretKey = synchronized(keyLock) {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        val existing = store.getKey(KEY_ALIAS, null)
        if (existing != null) return@synchronized existing as SecretKey
        if (!create) throw UnrecoverableKeyException("Credential key unavailable")
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        generator.init(
            KeyGenParameterSpec.Builder(
                KEY_ALIAS,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .setRandomizedEncryptionRequired(true)
                .build(),
        )
        generator.generateKey()
    }
}
