package dev.mzizi.core

import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

/** Every part's recorded answers, which Rust, the browser and Swift are held to as well. */
class MziziCoreTest {
    private val files =
        File(System.getProperty("mzizi.cases")).listFiles { it -> it.name.endsWith(".cases.json") }!!.sorted()

    @Test
    fun `gives the recorded answer to every case`() {
        var ran = 0
        for (file in files) {
            val part = file.name.removeSuffix(".cases.json")
            for (case in Json.parseToJsonElement(file.readText()).jsonObject.getValue("cases").jsonArray) {
                val one: JsonObject = case.jsonObject
                val answer = MziziCore.step(part, one.getValue("input").toString())
                val say = one.getValue("say").jsonPrimitive.content
                assertEquals(one.getValue("output"), Json.parseToJsonElement(answer), "$part: $say")
                ran += 1
            }
        }
        assertTrue(ran > 0, "no cases were found")
        println("$ran cases, ${files.size} part(s)")
    }

    @Test
    fun `answers a wrong input instead of stopping the app`() {
        for (input in listOf("", "{", "no")) {
            assertTrue("error" in Json.parseToJsonElement(MziziCore.step("registration", input)).jsonObject, input)
        }
        assertTrue("error" in Json.parseToJsonElement(MziziCore.step("nothing", "{}")).jsonObject)
    }
}
