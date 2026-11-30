<?php
echo "before\n";
function f()
{
    interface I
    {
        function m();
    }
}
echo "after\n";
