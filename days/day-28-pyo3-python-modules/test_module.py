"""
Day 28: PyO3 - Building Python Modules - Test Script

Run after building: maturin develop
Usage: python test_module.py
"""

import day_28

def test_exercise_1_2():
    """Test Counter class"""
    print("=== Exercise 1 & 2: Counter Class ===")
    
    # TODO: Uncomment when you implement Counter
    # counter = day_28.Counter()
    # print(f"Initial count: {counter.count}")
    # assert counter.count == 0
    
    # counter.increment()
    # print(f"After increment: {counter.count}")
    # assert counter.count == 1
    
    # counter.add(5)
    # print(f"After add(5): {counter.count}")
    # assert counter.count == 6
    
    # counter.reset()
    # print(f"After reset: {counter.count}")
    # assert counter.count == 0
    
    print("✓ Exercise 1 & 2 passed\n")


def test_exercise_3():
    """Test Point class"""
    print("=== Exercise 3: Point Class ===")
    
    # TODO: Uncomment when you implement Point
    # point = day_28.Point(3.0, 4.0)
    # print(f"Point: {point}")
    # print(f"x: {point.x}, y: {point.y}")
    # assert point.x == 3.0
    # assert point.y == 4.0
    
    # distance = point.distance_from_origin()
    # print(f"Distance from origin: {distance}")
    # assert distance == 5.0
    
    print("✓ Exercise 3 passed\n")


def test_exercise_4():
    """Test Temperature class"""
    print("=== Exercise 4: Temperature Class ===")
    
    # TODO: Uncomment when you implement Temperature
    # temp = day_28.Temperature(0.0)
    # print(f"Temperature: {temp}")
    
    # fahrenheit = temp.to_fahrenheit()
    # print(f"0°C = {fahrenheit}°F")
    # assert fahrenheit == 32.0
    
    # kelvin = temp.to_kelvin()
    # print(f"0°C = {kelvin}K")
    # assert kelvin == 273.15
    
    # temp2 = day_28.Temperature(100.0)
    # print(f"100°C = {temp2.to_fahrenheit()}°F")
    # assert temp2.to_fahrenheit() == 212.0
    
    print("✓ Exercise 4 passed\n")


def test_exercise_5():
    """Test DataProcessor class"""
    print("=== Exercise 5: DataProcessor Class ===")
    
    # TODO: Uncomment when you implement DataProcessor
    # processor = day_28.DataProcessor()
    # print(f"Initial: {processor}")
    # assert processor.count() == 0
    # assert processor.mean() is None
    
    # processor.add(10.0)
    # processor.add(20.0)
    # processor.add(30.0)
    # print(f"After adding data: {processor}")
    # print(f"Count: {processor.count()}")
    # print(f"Mean: {processor.mean()}")
    # assert processor.count() == 3
    # assert processor.mean() == 20.0
    
    # print(f"Data: {processor.data}")
    
    print("✓ Exercise 5 passed\n")


def demo_usage():
    """Demonstrate real-world usage"""
    print("=== Real-World Usage Demo ===")
    
    # TODO: Uncomment when classes are implemented
    # # Process sensor data
    # processor = day_28.DataProcessor()
    # sensor_readings = [23.5, 24.1, 23.8, 24.3, 23.9]
    # 
    # for reading in sensor_readings:
    #     processor.add(reading)
    # 
    # print(f"Processed {processor.count()} sensor readings")
    # print(f"Average temperature: {processor.mean():.2f}°C")
    # 
    # # Convert to other units
    # avg_temp = day_28.Temperature(processor.mean())
    # print(f"Average in Fahrenheit: {avg_temp.to_fahrenheit():.2f}°F")
    # print(f"Average in Kelvin: {avg_temp.to_kelvin():.2f}K")
    
    print("Demo complete\n")


if __name__ == "__main__":
    print("Day 28: PyO3 - Building Python Modules - Tests\n")
    
    try:
        test_exercise_1_2()
        test_exercise_3()
        test_exercise_4()
        test_exercise_5()
        demo_usage()
        
        print("=" * 50)
        print("All tests passed! 🎉")
        print("=" * 50)
        
    except AssertionError as e:
        print(f"\n❌ Test failed: {e}")
    except AttributeError as e:
        print(f"\n⚠️  Class/method not implemented yet: {e}")
        print("Uncomment the code in lib.rs and rebuild with 'maturin develop'")
    except Exception as e:
        print(f"\n❌ Error: {e}")
