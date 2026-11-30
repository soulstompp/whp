<?php
// A failed assertion no frame catches ends the page as an uncaught AssertionError, its trace
// showing the description it was given.
function check(int $n) {
    assert($n % 2 === 0 && $n > 0);
}
check(4);
echo "checked\n";
check(3);
echo "not reached\n";
