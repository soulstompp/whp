<?php
echo "before\n";
interface I
{
    function m() {} // refused here
}
echo "after\n";
