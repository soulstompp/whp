<?php
echo "a\n";
function f()
{
    $this->a = 1; // refused here
}
echo "b\n";
