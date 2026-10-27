// Minimal host tree for the real React reconciler, not a browser/layout model.
// Unlike static markup, it detects retained orphan nodes across keyed updates.
class HostNode {
  constructor(type, document, text = "") {
    this.nodeType = type === "#text" ? 3 : type === "#document" ? 9 : 1;
    this.nodeName = this.tagName = type.toUpperCase(); this.ownerDocument = document;
    this.namespaceURI = "http://www.w3.org/1999/xhtml";
    this.children = []; this.parentNode = null; this.attributes = {}; this.style = {};
    this._text = text; this.listeners = {};
  }
  appendChild(node) { if (node.parentNode) node.parentNode.removeChild(node); this.children.push(node); node.parentNode = this; return node; }
  insertBefore(node, before) {
    if (node === before) return node;
    if (node.parentNode) node.parentNode.removeChild(node);
    const i = this.children.indexOf(before); if (i < 0) throw Error("missing insertion target");
    this.children.splice(i, 0, node); node.parentNode = this; return node;
  }
  removeChild(node) { const i = this.children.indexOf(node); if (i < 0) throw Error("missing child"); this.children.splice(i, 1); node.parentNode = null; return node; }
  setAttribute(name, value) { this.attributes[name] = String(value); }
  removeAttribute(name) { delete this.attributes[name]; }
  addEventListener(name, callback) { this.listeners[name] = callback; }
  removeEventListener(name) { delete this.listeners[name]; }
  get firstChild() { return this.children[0] ?? null; }
  get lastChild() { return this.children.at(-1) ?? null; }
  get options() { return this.children.filter(n => n.tagName === "OPTION"); }
  get nextSibling() { return this.parentNode?.children[this.parentNode.children.indexOf(this) + 1] ?? null; }
  get textContent() { return this._text + this.children.map(n => n.textContent).join(""); }
  set textContent(value) { this.children.forEach(n => n.parentNode = null); this.children = []; this._text = String(value); }
  set nodeValue(value) { this._text = String(value); }
  get nodeValue() { return this._text; }
}
function install() {
  const document = new HostNode("#document", null); document.ownerDocument = document;
  document.createElement = type => new HostNode(type, document);
  document.createElementNS = (_, type) => document.createElement(type);
  document.createTextNode = text => new HostNode("#text", document, text);
  const window = {document, HTMLElement: HostNode, HTMLIFrameElement: class {}, addEventListener() {}, removeEventListener() {}};
  document.defaultView = window;
  global.window = window; global.document = document; global.IS_REACT_ACT_ENVIRONMENT = true;
  const root = document.createElement("div"); document.appendChild(root);
  return {root, all: () => { const visit = n => [n, ...n.children.flatMap(visit)]; return visit(root); }};
}
module.exports = {install};
