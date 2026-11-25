<?php
echo "before\n";
function f()
{
    interface I
    {
        function m() {} // refused here
    }
}
echo "after\n";
