<?php
echo "before\n";
class C
{
    function __toString($x) { return ""; } // refused here
}
echo "after\n";
