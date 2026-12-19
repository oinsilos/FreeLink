package dev.freelink.freelink

data class CredentialEnvelopeParts(val iv: ByteArray, val ciphertext: ByteArray)

object CredentialEnvelope {
    private const val VERSION = 1
    private const val IV_LENGTH = 12
    private const val TAG_LENGTH_BYTES = 16

    fun encode(iv: ByteArray, ciphertext: ByteArray): ByteArray {
        require(iv.size == IV_LENGTH && ciphertext.size >= TAG_LENGTH_BYTES)
        return byteArrayOf(VERSION.toByte(), IV_LENGTH.toByte()) + iv + ciphertext
    }

    fun decode(blob: ByteArray): CredentialEnvelopeParts {
        require(blob.size >= 2 + IV_LENGTH + TAG_LENGTH_BYTES)
        require((blob[0].toInt() and 0xff) == VERSION)
        val ivLength = blob[1].toInt() and 0xff
        require(ivLength == IV_LENGTH && blob.size >= 2 + ivLength + TAG_LENGTH_BYTES)
        return CredentialEnvelopeParts(
            blob.copyOfRange(2, 2 + ivLength),
            blob.copyOfRange(2 + ivLength, blob.size),
        )
    }
}
