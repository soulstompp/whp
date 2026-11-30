<?php
echo "a\n";
function f()
{
    return static::class; // refused here
}
echo "b\n";
