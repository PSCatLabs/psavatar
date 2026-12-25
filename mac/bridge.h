#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
char *avatar_catalog(void);
void avatar_reset(uint64_t);
bool avatar_state(const char *actor, uint32_t mode, const char *directory);
const uint8_t *avatar_frame(uint64_t samples, uint32_t sample_rate, uint64_t idle_us, bool view);
char *avatar_reply(uint64_t turn, const char *actor, const char *directory, const char *text, const char *history, bool greeting);
const uint8_t *avatar_preview(const char *actor, size_t *length);
void avatar_free(char *response);
