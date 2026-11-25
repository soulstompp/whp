<?php
echo "before\n";
class A
{
    final function m() {}
}
if (true) {
    class B extends A
    {
        function m() {} // refused here
    }
}
echo "after\n";
