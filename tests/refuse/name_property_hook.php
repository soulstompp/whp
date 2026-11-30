<?php
echo "a\n";
class A
{
    public string $s { // refused here
        get => 'x';
    }
}
echo (new A)->s, "\n";
