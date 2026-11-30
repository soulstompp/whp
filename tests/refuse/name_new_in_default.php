<?php
echo "a\n";
class A {}
function f($a = [new A]) // refused here
{
    return count($a);
}
echo f(), "\n";
