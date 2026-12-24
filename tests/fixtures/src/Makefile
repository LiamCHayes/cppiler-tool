SOURCES := $(wildcard *.cpp)

all: $(SOURCES:.cpp=.check)

%.check: %.cpp
	g++ -std=c++20 -Wall -fsyntax-only $<

.PHONY: all
