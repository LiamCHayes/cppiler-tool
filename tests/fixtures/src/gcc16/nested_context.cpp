template <class T>
concept Sized = requires(T t) { t.size(); };

template <Sized T>
void measure(T) {}

template <class T>
typename T::type get(T) { return {}; }

struct Empty {};

int main() {
    measure(3);
    get(Empty{});
}
