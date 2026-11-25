<?php
echo "before\n";
function A() { return "f"; }
class A
{
}
echo A(), get_class(new A), "\n";
echo "after\n";
