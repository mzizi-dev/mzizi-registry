package dev.mzizi.core

import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer

/** One call for every part: what it was given and what the person did go in, what to draw comes out. */
object MziziCore {
    private interface C : Library {
        fun mzizi_core_step(part: String, input: String): Pointer?

        fun mzizi_core_free(answer: Pointer?)
    }

    private const val UTF8 = "UTF-8"

    private val c =
        Native.load("mzizi_core_host", C::class.java, mapOf(Library.OPTION_STRING_ENCODING to UTF8))

    /**
     * @param part the part's name, such as `registration`
     * @param input its `props`, the `state` it gave last time and an `event`, as JSON
     * @return the new `state`, the `view` to draw and what to tell the app, as JSON
     */
    fun step(
        part: String,
        input: String,
    ): String {
        val answer = checkNotNull(c.mzizi_core_step(part, input)) { "mzizi-core gave no answer" }
        try {
            return answer.getString(0, UTF8)
        } finally {
            c.mzizi_core_free(answer)
        }
    }
}
