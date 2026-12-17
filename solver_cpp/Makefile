CXX = clang++
CXXFLAGS = -std=c++17 -O3 -DNDEBUG -Wall -Wextra

# Ban nop bai: block_solver. periodic_solver la ban cu, chi de so sanh (make periodic_solver).
all: block_solver

periodic_solver: main.cpp geom.hpp json.hpp sparrow.hpp
	$(CXX) $(CXXFLAGS) main.cpp -o periodic_solver

block_solver: block_solver.cpp engine.hpp atomic_write.hpp main.cpp geom.hpp json.hpp sparrow.hpp
	$(CXX) $(CXXFLAGS) -march=native -fopenmp-simd -pthread block_solver.cpp -o block_solver

clean:
	rm -f periodic_solver block_solver
