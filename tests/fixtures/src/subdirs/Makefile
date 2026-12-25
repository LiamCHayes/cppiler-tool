all: lib app main

lib app:
	$(MAKE) -C $@

main:
	g++ -std=c++20 -Wall -fsyntax-only main.cpp

.PHONY: all lib app main
