<?php
// mhash(), deprecated whole, given what its parameters refuse: PHP deprecates the function
// before it takes them, and whp refuses the call by name.
echo "before\n";
try {
    mhash([], 'x'); // refused here
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
