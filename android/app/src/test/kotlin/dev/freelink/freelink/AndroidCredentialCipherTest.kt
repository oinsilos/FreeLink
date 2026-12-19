package dev.freelink.freelink

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class AndroidCredentialCipherTest {
    private val iv = ByteArray(12) { it.toByte() }
    private val ciphertext = ByteArray(19) { (it + 30).toByte() }

    @Test
    fun envelopeRoundTripPreservesBytes() {
        val blob = CredentialEnvelope.encode(iv, ciphertext)
        assertEquals(1, blob[0].toInt())
        val decoded = CredentialEnvelope.decode(blob)
        assertArrayEquals(iv, decoded.iv)
        assertArrayEquals(ciphertext, decoded.ciphertext)
    }

    @Test
    fun rejectsUnknownVersionTruncatedTagAndInvalidIvLength() {
        val blob = CredentialEnvelope.encode(iv, ciphertext)
        for (invalid in listOf(
            byteArrayOf(),
            blob.copyOf().also { it[0] = 2 },
            blob.copyOf().also { it[1] = 11 },
            blob.copyOf(29),
        )) {
            assertThrows(IllegalArgumentException::class.java) {
                CredentialEnvelope.decode(invalid)
            }
        }
    }

    @Test
    fun encoderRejectsInvalidProviderOutput() {
        assertThrows(IllegalArgumentException::class.java) {
            CredentialEnvelope.encode(ByteArray(11), ciphertext)
        }
        assertThrows(IllegalArgumentException::class.java) {
            CredentialEnvelope.encode(iv, ByteArray(15))
        }
    }

    @Test
    fun aliasIsApplicationSpecific() {
        assertEquals("FreeLink/credentials/aes-gcm/v1", AndroidCredentialCipher.KEY_ALIAS)
    }
}
