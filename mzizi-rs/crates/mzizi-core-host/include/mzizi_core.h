/* mzizi-core for Swift, Kotlin and anything else that calls C. */
#ifndef MZIZI_CORE_H
#define MZIZI_CORE_H

#ifdef __cplusplus
extern "C" {
#endif

/* One step of a part: its name and its input as JSON, UTF-8, ending in a zero
 * byte. The answer is JSON too. Give it back to mzizi_core_free. */
char *mzizi_core_step(const char *part, const char *input);

/* Free an answer. Null is fine. */
void mzizi_core_free(char *answer);

#ifdef __cplusplus
}
#endif
#endif
