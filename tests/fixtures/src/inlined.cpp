#include <cstring>

void use(char *);

static inline void fill(char *out) {
    std::strcpy(out, "far too long");
}

int main() {
    char small[4];
    fill(small);
    use(small);
}
