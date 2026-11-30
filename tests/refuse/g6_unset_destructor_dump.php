<?php
class Node
{
    public $parent = null;
    public $children = [];
    function insert(Node $node)
    {
        $node->parent = $this;
        $this->children[] = $node;
    }
    function __destruct()
    {
        echo "destruct\n";
        var_dump($this); // refused here
        unset($this->children);
    }
}
$a = new Node;
$a->insert(new Node);
unset($a);
echo "end\n";
