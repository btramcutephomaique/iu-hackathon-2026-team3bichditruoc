CXX = clang++
CXXFLAGS = -std=c++17 -O3 -DNDEBUG -Wall -Wextra -march=native -fopenmp-simd -pthread

all: block_solver

block_solver: block_solver.cpp engine.hpp atomic_write.hpp seed_solver.hpp geom.hpp json.hpp sparrow.hpp
	$(CXX) $(CXXFLAGS) block_solver.cpp -o block_solver

clean:
	rm -f block_solver
