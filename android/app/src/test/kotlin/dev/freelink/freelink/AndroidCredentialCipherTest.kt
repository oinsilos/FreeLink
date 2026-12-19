package dev.freelink.freelink

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.fail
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
            assertFails<IllegalArgumentException> {
                CredentialEnvelope.decode(invalid)
            }
        }
    }

    @Test
    fun encoderRejectsInvalidProviderOutput() {
        assertFails<IllegalArgumentException> {
            CredentialEnvelope.encode(ByteArray(11), ciphertext)
        }
        assertFails<IllegalArgumentException> {
            CredentialEnvelope.encode(iv, ByteArray(15))
        }
    }

    private inline fun <reified T : Throwable> assertFails(block: () -> Unit) {
        try {
            block()
        } catch (error: Throwable) {
            if (error is T) return
            throw error
        }
        fail("Expected ${T::class.java.simpleName}")
    }

    @Test
    fun aliasIsApplicationSpecific() {
        assertEquals("FreeLink/credentials/aes-gcm/v1", AndroidCredentialCipher.KEY_ALIAS)
    }
}
