package dev.freelink.freelink

import android.test.AndroidTestCase
import java.security.KeyStore

class AndroidCredentialCipherDeviceTest : AndroidTestCase() {
    private val identity = ByteArray(32) { it.toByte() }

    fun testKeystoreRoundTripAndFreshProviderNonce() {
        val cipher = AndroidCredentialCipher()
        val value = byteArrayOf(0, -1, 17)
        val first = cipher.encrypt(identity, value)
        val second = cipher.encrypt(identity, value)
        assertFalse(
            CredentialEnvelope.decode(first).iv.contentEquals(CredentialEnvelope.decode(second).iv),
        )
        assertTrue(value.contentEquals(AndroidCredentialCipher().decrypt(identity, first)))
        val keyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        assertNull(keyStore.getKey(AndroidCredentialCipher.KEY_ALIAS, null).encoded)
        val fresh = AndroidCredentialCipher().encrypt(identity, value)
        assertFalse(CredentialEnvelope.decode(first).iv.contentEquals(CredentialEnvelope.decode(fresh).iv))
    }

    fun testAuthenticationRejectsChangedCiphertextTagAndIdentity() {
        val cipher = AndroidCredentialCipher()
        val blob = cipher.encrypt(identity, ByteArray(24) { it.toByte() })
        for (index in listOf(14, blob.lastIndex)) {
            val changed = blob.copyOf().also { it[index] = (it[index].toInt() xor 1).toByte() }
            expectFailure { cipher.decrypt(identity, changed) }
        }
        expectFailure { cipher.decrypt(ByteArray(32) { 55 }, blob) }
        expectFailure { cipher.decrypt(identity, blob.copyOf().also { it[0] = 2 }) }
    }

    private fun expectFailure(action: () -> Unit) {
        try {
            action()
            fail("Expected credential operation to fail")
        } catch (_: java.security.GeneralSecurityException) {
        } catch (_: IllegalArgumentException) {
        }
    }
}
