<?php
echo "a\n";
class C
{
    const int|string X = 1; // refused here
}
echo C::X, "\n";
