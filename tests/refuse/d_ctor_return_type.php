<?php
echo "before\n";
class C
{
    function __construct(): void {} // refused here
}
echo "after\n";
