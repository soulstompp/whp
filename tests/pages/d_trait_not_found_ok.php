<?php
echo "before\n";
trait Nope {}
class C
{
    use Nope;
}
echo "after\n";
