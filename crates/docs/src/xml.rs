//! Minimal XML/HTML/SVG escaping and builder helpers.

/// Escapes text content for safe inclusion inside XML/HTML/SVG elements.
pub fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Escapes an XML/HTML/SVG attribute value (double-quoted).
pub fn escape_attr(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Lightweight streaming XML writer that guarantees well-formed escaping.
#[derive(Debug, Default, Clone)]
pub struct XmlWriter {
    buf: String,
}

impl XmlWriter {
    /// Creates an empty XML writer.
    pub fn new() -> Self {
        Self { buf: String::new() }
    }

    /// Creates an XML writer pre-seeded with the UTF-8 XML declaration.
    pub fn with_xml_decl() -> Self {
        Self {
            buf: String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n"),
        }
    }

    /// Opens an element without attributes.
    pub fn open(&mut self, tag: &str) -> &mut Self {
        self.buf.push('<');
        self.buf.push_str(tag);
        self.buf.push('>');
        self
    }

    /// Opens an element with escaped attribute pairs.
    pub fn open_attrs(&mut self, tag: &str, attrs: &[(&str, &str)]) -> &mut Self {
        self.buf.push('<');
        self.buf.push_str(tag);
        for &(k, v) in attrs {
            self.buf.push(' ');
            self.buf.push_str(k);
            self.buf.push_str("=\"");
            self.buf.push_str(&escape_attr(v));
            self.buf.push('"');
        }
        self.buf.push('>');
        self
    }

    /// Emits a self-closing element with escaped attributes.
    pub fn empty(&mut self, tag: &str, attrs: &[(&str, &str)]) -> &mut Self {
        self.buf.push('<');
        self.buf.push_str(tag);
        for &(k, v) in attrs {
            self.buf.push(' ');
            self.buf.push_str(k);
            self.buf.push_str("=\"");
            self.buf.push_str(&escape_attr(v));
            self.buf.push('"');
        }
        self.buf.push_str("/>");
        self
    }

    /// Closes an element.
    pub fn close(&mut self, tag: &str) -> &mut Self {
        self.buf.push_str("</");
        self.buf.push_str(tag);
        self.buf.push('>');
        self
    }

    /// Appends escaped text content.
    pub fn text(&mut self, content: &str) -> &mut Self {
        self.buf.push_str(&escape_xml(content));
        self
    }

    /// Emits a simple `<tag ...>escaped text</tag>` element.
    pub fn text_elem(&mut self, tag: &str, attrs: &[(&str, &str)], content: &str) -> &mut Self {
        self.open_attrs(tag, attrs).text(content).close(tag)
    }

    /// Appends raw pre-escaped XML/SVG/HTML markup.
    pub fn raw(&mut self, markup: &str) -> &mut Self {
        self.buf.push_str(markup);
        self
    }

    /// Appends a newline for readable output.
    pub fn nl(&mut self) -> &mut Self {
        self.buf.push('\n');
        self
    }

    /// Consumes the writer and returns the final string.
    pub fn finish(self) -> String {
        self.buf
    }
}
