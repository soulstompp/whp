<?php
echo "before\n";
class C {
    function __get(?string $n) { return 1; }
    function __unset(int $n) {}
}
