package dev.freelink.freelink

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test

class AndroidCredentialCipherDeviceTest {
    private val identity = ByteArray(32) { it.toByte() }

    @Test
    fun keystoreRoundTripAndFreshProviderNonce() {
        val cipher = AndroidCredentialCipher()
        val value = byteArrayOf(0, -1, 17)
        val first = cipher.encrypt(identity, value)
        val second = cipher.encrypt(identity, value)
        assertFalse(
            CredentialEnvelope.decode(first).iv.contentEquals(CredentialEnvelope.decode(second).iv),
        )
        assertArrayEquals(value, AndroidCredentialCipher().decrypt(identity, first))
        val keyStore = java.security.KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        assertNull(keyStore.getKey(AndroidCredentialCipher.KEY_ALIAS, null).encoded)
    }

    @Test
    fun authenticationRejectsChangedCiphertextTagAndIdentity() {
        val cipher = AndroidCredentialCipher()
        val blob = cipher.encrypt(identity, ByteArray(24) { it.toByte() })
        for (index in listOf(14, blob.lastIndex)) {
            val changed = blob.copyOf().also { it[index] = (it[index].toInt() xor 1).toByte() }
            assertThrows(Exception::class.java) { cipher.decrypt(identity, changed) }
        }
        assertThrows(Exception::class.java) { cipher.decrypt(ByteArray(32) { 55 }, blob) }
        assertThrows(Exception::class.java) {
            cipher.decrypt(identity, blob.copyOf().also { it[0] = 2 })
        }
    }
}
