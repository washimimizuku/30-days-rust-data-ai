"""
Day 27: PyO3 - Python Bindings Basics - Test Script

Run this after building the module with: maturin develop

Usage:
    python test_module.py
"""

import day_27

def test_exercise_1():
    """Test simple functions"""
    print("=== Exercise 1: Simple Functions ===")
    
    # Test add (provided)
    result = day_27.add(5, 3)
    print(f"add(5, 3) = {result}")
    assert result == 8, "add function failed"
    
    # TODO: Uncomment when you implement these
    # result = day_27.multiply(5, 3)
    # print(f"multiply(5, 3) = {result}")
    # assert result == 15.0
    
    # greeting = day_27.greet("Alice")
    # print(f"greet('Alice') = {greeting}")
    # assert "Alice" in greeting
    
    print("✓ Exercise 1 passed\n")


def test_exercise_2():
    """Test working with lists"""
    print("=== Exercise 2: Working with Lists ===")
    
    # TODO: Uncomment when you implement these
    # numbers = [1, 2, 3, 4, 5]
    # result = day_27.sum_list(numbers)
    # print(f"sum_list({numbers}) = {result}")
    # assert result == 15
    
    # numbers = [-2, -1, 0, 1, 2]
    # result = day_27.filter_positive(numbers)
    # print(f"filter_positive({numbers}) = {result}")
    # assert result == [1, 2]
    
    print("✓ Exercise 2 passed\n")


def test_exercise_3():
    """Test returning multiple values"""
    print("=== Exercise 3: Return Multiple Values ===")
    
    # TODO: Uncomment when you implement this
    # numbers = [1.0, 2.0, 3.0, 4.0, 5.0]
    # sum_val, mean, max_val = day_27.stats(numbers)
    # print(f"stats({numbers}):")
    # print(f"  Sum: {sum_val}")
    # print(f"  Mean: {mean}")
    # print(f"  Max: {max_val}")
    # assert sum_val == 15.0
    # assert mean == 3.0
    # assert max_val == 5.0
    
    print("✓ Exercise 3 passed\n")


def test_exercise_4():
    """Test error handling"""
    print("=== Exercise 4: Error Handling ===")
    
    # TODO: Uncomment when you implement this
    # result = day_27.divide(10.0, 2.0)
    # print(f"divide(10.0, 2.0) = {result}")
    # assert result == 5.0
    
    # try:
    #     day_27.divide(10.0, 0.0)
    #     assert False, "Should have raised an error"
    # except ValueError as e:
    #     print(f"divide(10.0, 0.0) raised: {e}")
    #     print("✓ Error handling works correctly")
    
    print("✓ Exercise 4 passed\n")


def test_exercise_5():
    """Test data processing for AI"""
    print("=== Exercise 5: Data for AI ===")
    
    # TODO: Uncomment when you implement these
    # amounts = [100.0, 200.0, 300.0]
    # tax_rate = 0.1  # 10% tax
    # result = day_27.process_sales(amounts, tax_rate)
    # print(f"process_sales({amounts}, {tax_rate}) = {result}")
    # assert result == [110.0, 220.0, 330.0]
    
    # amounts = [10.0, 20.0, 30.0]
    # quantities = [2, 3, 1]
    # revenue = day_27.calculate_revenue(amounts, quantities)
    # print(f"calculate_revenue({amounts}, {quantities}) = {revenue}")
    # assert revenue == 110.0  # (10*2) + (20*3) + (30*1)
    
    print("✓ Exercise 5 passed\n")


def performance_comparison():
    """Compare Rust vs Python performance"""
    print("=== Performance Comparison ===")
    
    import time
    
    # Python version
    def sum_of_squares_python(n):
        return sum(i * i for i in range(n))
    
    n = 1_000_000
    
    # Python
    start = time.time()
    py_result = sum_of_squares_python(n)
    py_time = time.time() - start
    
    # TODO: Uncomment when you implement sum_of_squares in Rust
    # Rust
    # start = time.time()
    # rust_result = day_27.sum_of_squares(n)
    # rust_time = time.time() - start
    
    # print(f"Python: {py_time:.4f}s (result: {py_result})")
    # print(f"Rust: {rust_time:.4f}s (result: {rust_result})")
    # print(f"Speedup: {py_time / rust_time:.2f}x")
    
    print(f"Python: {py_time:.4f}s (result: {py_result})")
    print("(Implement sum_of_squares in Rust to see the speedup!)\n")


if __name__ == "__main__":
    print("Day 27: PyO3 - Python Bindings Basics - Tests\n")
    
    try:
        test_exercise_1()
        test_exercise_2()
        test_exercise_3()
        test_exercise_4()
        test_exercise_5()
        performance_comparison()
        
        print("=" * 50)
        print("All tests passed! 🎉")
        print("=" * 50)
        
    except AssertionError as e:
        print(f"\n❌ Test failed: {e}")
    except AttributeError as e:
        print(f"\n⚠️  Function not implemented yet: {e}")
        print("Uncomment the function in lib.rs and rebuild with 'maturin develop'")
    except Exception as e:
        print(f"\n❌ Error: {e}")
