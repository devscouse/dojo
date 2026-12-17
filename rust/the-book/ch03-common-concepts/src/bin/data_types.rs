fn main() {
    /* Scalar Types
     * These types represent a single value. Rust has four: integers, floats, booleans, and characters.
     */

    /* Integer Types
     * Integer types are specified by declaring the size and whether the value should be signed or
     * unsigned.
     *
     * E.g. i8 is a signed 8-bit integer, u32 is a 32-bit unsigned integer.
     *
     * Integer literals (how we actually type the value into the program) can be given in any of the
     * following formats:
     *
     * Decimal 98_222 (with optional underscore separators)
     * Hex 0xff
     * Octal 0o77
     * Binary 0b1111_0000
     * Byte (u8 only) b'A'
     *
     * The Rust default is i32 which works for most cases.
     */

    let _value: u32 = 83_203;
    let _value: i32 = -34_201;

    /* Floating Point Types
     * Rust's float types are f32 and f64. The default type is f64 because it offers the same speed on
     * modern CPUs
     */
    let _value = 2.0; // f64
    let _value: f32 = 2.0; //f32

    /* Numeric Operations
     */
    let _value = 5 + 10; // addition
    let _value = 95.5 - 4.3; // subtraction
    let _value = 4 * 30; // multiplication
    let _value = 56.7 / 32.2; // division
    let _value = -5 / 3; // truncated division, results in -1
    let _value = 43 % 5; // remainder

    /* Boolean Type
     */
    let _value = true;
    let _value: bool = false;

    /* Character Type
     * char literals are given with single quotation marks. It is 4 bytes and represents a unicode
     * scalar value.
     */
    let _value = 'z';
    let _value: char = 'Z';
    let _value = '😻';

    /* Compound Types */

    /* Tuple
     * General way of grouping together a fixed number of values into one type.
     */
    let _value: (i32, f64, u8) = (500, 65.4, 1);
    let _value0 = _value.0; // access by index
    let (_value0, _value1, _value2) = _value; // access by destructuring

    /* Array
     * Every element of an array contains a value of a uniform type. Unlike other languages, arrays have
     * a fixed length.
     *
     * They are useful when you want your data allocated on the stack (same as other types we have
     * seen so far), rather than the heap, or, if you want to ensure that there is always a fixed
     * number of elements (e.g. the names of month in the year).
     *
     * If you try to access an element that is outside of the bounds of the array you will get a
     * runtime error. This is an example of Rust's memory safety principles.
     */
    let _value = [1, 2, 3, 4, 5];
    let _value: [i32; 5] = [1, 2, 3, 4, 5]; // Explicit type on the array
    let _value = [3; 5]; // Initialize with a repeating value => [3, 3, 3, 3, 3]

    let _value = _value[0]; // Access through indexing
}
