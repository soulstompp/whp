<?php
echo "before\n";
class C // refused here
{
    use Nope;
}
echo "after\n";
