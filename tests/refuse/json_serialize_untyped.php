<?php
class Old implements JsonSerializable {
    public function jsonSerialize() { return 1; }
}
echo json_encode(new Old), "\n";
