(open_tag name: (node_identifier) @tag)
(close_tag name: (node_identifier) @tag)
(self_closing_element_node name: (node_identifier) @tag)
(node_attribute name: (node_identifier) @attribute)

[
  (string_literal)
  (raw_string_literal)
] @string
