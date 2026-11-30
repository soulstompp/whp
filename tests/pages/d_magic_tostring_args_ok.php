<?php
echo "before\n";
class C
{
    function __toString() { return ""; }
}
echo "after\n";
