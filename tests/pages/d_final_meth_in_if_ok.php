<?php
echo "before\n";
class A
{
    function m() {}
}
if (true) {
    class B extends A
    {
        function m() {}
    }
}
echo "after\n";
