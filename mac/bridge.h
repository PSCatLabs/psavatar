#include <stdint.h>
#include <stdbool.h>
void avatar_reset(uint64_t);
bool avatar_state(uint32_t actor, uint32_t mode, const char *directory);
const uint8_t *avatar_frame(uint64_t samples, uint32_t sample_rate, uint64_t idle_us, bool view);
char *avatar_reply(uint64_t turn, uint32_t actor, const char *directory, const char *text, const char *history);
void avatar_free(char *response);
