<?php
echo "before\n";
interface A {
    function m(): int;
}
interface B extends A {
    function m(): int|string;
}
echo "after\n";
