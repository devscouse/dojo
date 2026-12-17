/* Like immutable variables constants are values bound to name and not allowed to change.
 *
 * However, constants are strictly immutable, whilst variables can be made mutable. Also their type
 * must be declared.
 *
 * They can be declared in any scope, including the global scope, which makes them useful for values
 * that many parts of code need to know about.
 *
 * Lastly, constants may be set be set only a constant expression, not the result of a value that
 * could only be computed at runtime.
 *
 * e.g. const HOURS_IN_SECONDS: u32 = 60 * 60;
 */

fn main() {
    /* New variables can be declared with the same name as a previous variable, with the first
     * being shadowed by the second.
     *
     * This is different than a mutable variable. For one shadowing allows us to perform a few
     * transformations on a value but then have it be immutable after those transformations are
     * complete.
     *
     * The other difference is that we are creating a new variable, allowing us to change the type
     * of the value but use the same name.
     */
    let x = 5;
    println!("\nShadowing\n---\nx is set to {x}");

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }
    println!("The value of x after exiting the inner scope is: {x}");
}
