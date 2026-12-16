# SPDX-License-Identifier: GPL-3.0-or-later
from pathlib import Path
import base64, json, os, re
from html import escape
from metadata import META, ORIGIN, PATHS, REPO, route
from xml.etree import ElementTree as ET
os.chdir(Path(__file__).parent)

import markdown
from bs4 import BeautifulSoup

def read(n):return Path(n).read_text('utf-8-sig')
def b64(data):return base64.b64encode(data).decode()
def font(f):return b64(Path(f+'.woff2').read_bytes())
icons=dict(terminal="m4 5 7 7-7 7m9 0h8",search="M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0Zm-2 5 6 6",out="M6 18 18 6M6 6h12v12",arrow="M4 12h16m-7-7 7 7-7 7",book="M12 6c-3-2-6-2-10-1v14c4-1 7-1 10 1 3-2 6-2 10-1V5c-4-1-7-1-10 1Zm0 0v14",pause="M8 5v14m8-14v14",play="M6 4v16l13-8Z",left="m15 6-6 6 6 6",right="m9 6 6 6-6 6",down="m6 9 6 6 6-6",menu="M3 6h18M3 12h18M3 18h18",copy="M8 10a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-9a2 2 0 0 1-2-2ZM15 5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2",check="m4 12 5 5L20 6",link="m10 13 4-4M8 10l-3 3a4.25 4.25 0 0 0 6 6l3-3m2-2 3-3a4.25 4.25 0 0 0-6-6l-3 3",file="M5 3h9l5 5v13H5Zm8 0v6h6M9 13h6m-6 4h6",hash="M10 3 6 21M18 3l-4 18M4 9h17M3 15h17",keys="M2 5h20v14H2Zm4 4h.3m3.7 0h.3m3.7 0h.3m3.7 0h.3M7 15h10",paint="M12 3a9 9 0 1 0 0 18c4 0-1-6 3-6h2c6 0 5-12-5-12ZM7 12h.2M9 8h.2M14 7h.2M17 10h.2",history="M3 12a9 9 0 1 1 3 7m-3-12v5h5m4-5v6l4 2",code="M7 7l-5 5 5 5M17 7l5 5-5 5M14 4l-4 16",git="M6 3v14m0 0a2.5 2.5 0 1 0 .1 0M18 8a2.5 2.5 0 1 0-.1 0M6 16c7 0 12-1 12-8",info="M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0Zm-9 4v-5m0-4v.5")
icons={k:v for k,v in icons.items() if k in ['terminal','search','pause','play','down','menu','copy','check','link','file','hash','info','history']}
icons.update({'sun': 'M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5', 'moon': 'M21 13A9.1 9.1 0 1 1 11 3a7.5 7.5 0 0 0 10 10Z', 'download': 'M12 3v12m-5-5 5 5 5-5M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4', 'sliders': 'M3 7h3m5 0h10M3 17h10m5 0h3M11 7a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0Zm7 10a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0Z', 'plug': 'M9 3v5m6-5v5M5 8h14M7 8v4a5 5 0 1 0 10 0V8m-5 9v4', 'help': 'M21.5 12a9.5 9.5 0 1 1-19 0 9.5 9.5 0 1 1 19 0ZM9.1 9a3 3 0 1 1 4.7 2.6C12.4 12.5 12 13 12 14m0 3h.01', 'prompt': 'M5 3.5h14A2.5 2.5 0 0 1 21.5 6v12a2.5 2.5 0 0 1-2.5 2.5H5A2.5 2.5 0 0 1 2.5 18V6A2.5 2.5 0 0 1 5 3.5ZM7 9l3 3-3 3m6 0h4', 'compass': 'M21.5 12a9.5 9.5 0 1 1-19 0 9.5 9.5 0 0 1 19 0ZM16.3 7.7l-2.8 5.8-5.8 2.8 2.8-5.8 5.8-2.8Z', 'branch': 'M6 4v12m0 0a2.75 2.75 0 1 0 .01 0M18 8.5a2.75 2.75 0 1 0-.01 0M6 16c0-6 12 0 12-7.5', 'pipe': 'M2 4h6v6H2zM16 14h6v6h-6zM8 7h2a2 2 0 0 1 2 2v6a2 2 0 0 0 2 2h2', 'keyboard': 'M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2ZM6 9h.01M10 9h.01M14 9h.01M18 9h.01M6 12h.01M10 12h.01M14 12h.01M18 12h.01M9 15h6', 'linux': 'M8 9c0-4 1.25-7 4-7s4 3 4 7c1.8 2.4 3.5 5.1 3.5 8M4.5 17C4.5 14 6 11.6 8 9M9.3 7h.01m5.4 0h.01M10 9.4l2 1.2 2-1.2M8 15c.2-1.1.6-2 1.2-2.8M16 15a9 9 0 0 0-1.2-2.8M5.2 17l-2.4 2.3q-.5 1 1 1.3l4.8 1q2 .3 1-1.6l-2.7-3q-.9-1-1.7 0ZM18.8 17l2.4 2.3q.5 1-1 1.3l-4.8 1q-2 .3-1-1.6l2.7-3q.9-1 1.7 0ZM10 20h4', 'folder': 'M2.5 7V5c0-1 .8-1.5 1.8-1.5h5l2.4 3H20A1.5 1.5 0 0 1 21.5 8v10a2 2 0 0 1-2 2h-15a2 2 0 0 1-2-2V7Z', 'code': 'm7 7-5 5 5 5m10-10 5 5-5 5M14 3l-4 18', 'book': 'M12 20c-2-2-6-2.5-10-1.5v-14c4-1 8-.5 10 1.5 2-2 6-2.5 10-1.5v14c-4-1-8-.5-10 1.5Zm0-14v14'})
icons['expand']='M4 9V4h5m6 0h5v5M4 15v5h5m6 0h5v-5'
symbols='<svg style="display:none" aria-hidden="true" xmlns="http://www.w3.org/2000/svg">'+''.join(f'<symbol id="i-{i}" viewBox="0 0 24 24"><path d="{d}"/></symbol>' for i,d in icons.items())+'''<symbol viewBox="0 0 24 24" id="i-github"><path stroke="none" fill="currentColor" d="M12 .8a11.5 11.5 0 0 0-3.63 22.42c.58.1.79-.25.79-.56v-2.14c-3.21.7-3.88-1.36-3.88-1.36-.52-1.34-1.28-1.7-1.28-1.7-1.04-.72.08-.7.08-.7 1.16.08 1.77 1.2 1.77 1.2 1.02 1.77 2.69 1.26 3.35.96.11-.75.4-1.26.73-1.55-2.56-.29-5.24-1.28-5.24-5.69 0-1.26.45-2.29 1.19-3.1-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.16 1.19a11 11 0 0 1 5.76 0c2.19-1.5 3.16-1.19 3.16-1.19.64 1.59.24 2.76.12 3.05.74.81 1.18 1.84 1.18 3.1 0 4.43-2.7 5.4-5.25 5.68.41.36.78 1.06.78 2.14v3.16c0 .31.2.67.79.56A11.5 11.5 0 0 0 12 .8Z"/></symbol></svg>'''
symbols=symbols[:-6]+'<symbol id="i-windows" viewBox="0 0 24 24"><path stroke="none" fill="currentColor" d="M2 3h9v8H2zM13 3h9v8h-9zM2 13h9v8H2zM13 13h9v8h-9z"/></symbol>\n<symbol id="i-macos" viewBox="0 0 24 24"><path stroke="none" fill="currentColor" d="M16.5 1c.2 2.6-1.8 5.3-4.5 5.2C11.8 3.9 14 1.2 16.5 1ZM20.5 8.5c-3 1.8-3.5 6.1.5 8.1-1 2.9-3.1 6.3-5.2 6-1.3-.1-1.8-.9-3.6-.9-1.7 0-2.6 1-3.9.9C5.7 22.4 2 15.9 3 11.7c.9-4.4 4.4-6.1 7.5-4.9 1.3.5 1.6.7 2.9.1 3.1-1.3 5.7-.4 7.1 1.6Z"/></symbol>'+'</svg>'
logo=read('Horizontal.svg')
favicon=logo.split('</g>')[0]+'</g></svg>'
favicon=re.sub(r'width="2000".*?viewBox=".*?"','viewBox="-0.1 -0.1 1.57 1.57"',favicon)
player=read("poise.js")
def highlight(m):
    s=m.group(2).rstrip('\n')
    def color(t):
        v=t.group()
        cl='str' if v.startswith(('"',"'")) else 'opt' if v.startswith('-') else 'note' if v.startswith('#') else 'cmd'
        return f'<span class="{cl}">{v}</span>'
    s=re.sub(r'''".*?"|'.*?'|(?m:^#.*$)|(?<!\w)--[\w-]+|\b(?:baash|fn|let|var|test|type|return|true|false|print|where|map|json\.write|sort_by|use|stream|echo|printf|exit|make|sudo|tar|shasum|sha256sum|Get-FileHash|export|bind|source|assert_eq|cd)\b''',color,s)
    lang=m.group(1)
    return f'<div class="snippet"><div class="lang">{lang}<button class="copy" aria-label="Copy code" title="Copy code">@i:copy@</button></div><pre tabindex="0"><code>{s}</code></pre></div>'
preview = read('preview.txt').strip()
if not re.fullmatch(r'preview-[0-9a-f]{12}', preview):
    raise ValueError('Expected preview-<12 hex characters>')
def page_html(raw):
    raw=raw.replace('@PREVIEW@',preview).replace('@REVISION@',preview[8:])
    raw=raw.replace('@KEYS@',read('keys.md') if Path('keys.md').exists() else '')
    out=markdown.markdown(raw,extensions=['fenced_code','tables','sane_lists'])
    out=re.sub(r'<pre><code class="language-([\w.-]+)">(.*?)</code></pre>',highlight,out,flags=re.S)
    return out.replace('<table>','<div class="tablewrap"><table>').replace('</table>','</table></div>')
groups={'Install':'download','Configuration':'sliders','Using BAASH':'prompt','BAASH Script':'code','Extensions':'plug','Help':'help'}
pages=[];nav='';last=None
for raw in re.split(r'^%% ',read('pages.md'),flags=re.M)[1:]:
    line,raw=raw.split('\n',1)
    group,key,title,short=(line+'|').split('|')[:4]
    short=short or title
    if group!=last:
        if last:nav+='</details>'
        last=group
        if group:nav+=f'<details><summary>@i:{groups[group]}@<span>{group}</span>@i:down@</summary>'
    lead={"docs":"@i:book@","tour":"@i:compass@","compare":"@i:sliders@","migrate":"@i:terminal@"}.get(key,"")
    nav+=f'<a class="navlink" href="#{key}">{lead}<span>{short}</span></a>'
    tree=BeautifulSoup(page_html(raw),'html.parser')
    for h in tree.find_all('h2'):
        anchor=key+'/'+re.sub('[^a-z0-9]+','-',h.get_text().lower()).strip('-')
        h['id']='sec-'+anchor;h['tabindex']='-1'
        h.append(BeautifulSoup(f'<a href="#{anchor}" aria-label="Link to this section">@i:link@</a>','html.parser'))
    trail='<a href="#docs">BAASH Docs</a>'+(f' <span aria-hidden="true" class="divider">/</span> <span>{group}</span>' if group else '')+(' <span aria-hidden="true" class="divider">/</span> '+short if key!='docs' else '')
    pages.append((key,title,f'<article data-page="{key}" data-group="{group}" hidden><div class="crumb">{trail}</div><h1 tabindex="-1">{title}</h1>{tree}'))
nav+='</details>'
guides={}
for i,(key,title,body) in enumerate(pages):
    pager=''
    for j in [i-1,i+1]:
        if 0<=j<len(pages):
            k,t,_=pages[j]
            pager+=f'<a href="#{k}"><small>'+('Previous' if j<i else 'Next')+'</small>'+t+'</a>'
        else:pager+='<span></span>'
    if key=='docs':body=re.sub(r'<div class="crumb">.*?</div>', '', body)
    guides[key]=body+'<nav class="pager" aria-label="Continue reading">'+pager+'</nav></article>\n'
def recording(name, title, alt, movie=False):
    poster = f'media/{name}.png'
    controls = f'<a href="{poster}" target="_blank" rel="noopener" aria-label="Open full-size {name} screenshot in a new tab">Screenshot</a>'
    if movie:
        controls += f'<button type="button" class="playback" aria-label="Play {name} demo">@i:play@ Play</button>'
        content = f'<video poster="{poster}" muted loop playsinline preload="none" aria-label="{alt}" data-src="media/{name}.mp4"></video>'
    else:
        content = f'<img src="{poster}" loading="lazy" alt="{alt}">'
    return f'<figure><figcaption><span>@i:terminal@ {title}</span>{controls}</figcaption>{content}</figure>'

def theme_gallery(group):
    choices = []
    # Compact prompt and git status -s, checked against BAASH in a Git worktree.
    for name, path_color, branch in [
        ('ridge','ff8755','87e1cd'), ('glacial','82d9ff','87e1cd'), ('ember','ff7845','89d7b3'),
        ('fern','bffa78','72ddc1'), ('cobalt','bae6ff','edfd91'), ('mallow','af2a58','6e408f')
    ]:
        scheme = json.loads(read(f'../brand/palettes/{name}.json'))
        rich = name in ('ridge','glacial')
        colors = {'surface': scheme['background'], 'text': scheme['foreground'],
                  'path': '#'+path_color, 'branch': '#'+branch, 'cursor': scheme['cursorColor'],
                  'git': '#'+path_color if rich else scheme['brightCyan'],
                  'option': '#a8baff' if rich else scheme['foreground'], 'modified': scheme['red']}
        style = ';'.join(f'--{key}:{value}' for key,value in colors.items())
        prompt = '<b>~/shop</b> <b class="branch">(main)</b> <b>$</b>'
        default = name == 'ridge'
        hint = 'Default' if default else 'Light' if name == 'mallow' else ''
        choices.append(f"""
<label class="themeChoice">
 <input type="radio" name="{group}" value="{name}" {'checked' if default else ''}>
 <span class="themeTitle">{name.title()} <small>{hint}</small><span class="mark">@i:check@</span></span>
 <span class="themeSample" style="{style}" aria-hidden="true">{prompt} <b class="git">git</b> status <span class="option">-s</span><br> <span class="modified">M</span> cart.php<br>{prompt} <span class="cursor"></span></span>
</label>""")
    return f"""
<div class="themeGallery">
 <div role="group" aria-label="Shell theme" class="themeGrid">{''.join(choices)}</div>
 <div class="snippet"><div class="lang"><span aria-live="polite">config.toml · Ridge</span><button class="copy" aria-label="Copy theme settings" title="Copy theme settings">@i:copy@</button></div><pre tabindex="0"><code>[appearance]
theme = "ridge"
prompt = "compact"</code></pre></div>
</div>"""

guides['themes'] = guides['themes'].replace('<div id="theme-gallery"></div>', theme_gallery('guide-theme'))
example = read('../examples/script/report.baax').split('test "')[0].strip()
example = re.sub(r'\b(type|fn|return|where|sort_by)\b', r'<span class="cmd">\1</span>', example)
example = re.sub(r'\b(Size|String|List|Stream|Entry)\b', r'<span class="opt">\1</span>', example)
home=read('home.html')
for key, value in {
    'HOME_THEMES': theme_gallery('home-theme'), 'EXAMPLE': example,
    'PROJECT': recording('project','Project commands','BAASH suggests the changed CartTest.php and runs it after confirmation.', True),
    'HISTORY': recording('history','History','Directory history filtered to Artisan commands with their results.'),
    'PIPELINE': recording('pipeline','Pipeline inspector','Three stages with exit codes 0, 1 and 0. Only grep returned a nonzero status.'),
    'SCRIPTDEMO': recording('script','BAASH Script','The report lists build.zip and nightly backup.tar. Its threshold test passes.', True)
}.items():
    home=home.replace('@'+key+'@',value)
site = Path("public")
assets = site / "assets"
assets.mkdir(parents=True, exist_ok=True)
paths = {key: route(key) for key in ["home", *guides]}
assert set(paths) == set(META) and set(PATHS) <= set(paths)
assert len(paths) == len(set(paths.values())) == 1 + len(pages)

def write(file, data):
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(data, encoding="utf-8", newline="\n")

def compact(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")

def social_image(key):
    for image, keys, alt in [
        ("script", {"script","report","script-cli"}, "A typed inventory report running in BAASH Script"),
        ("history", {"history"}, "Command history filtered by directory in BAASH"),
        ("pipeline", {"pipelines"}, "BAASH shows the exit status of each pipeline stage"),
        ("project", {"projects","adapters","plugins","tour","completion"}, "Project commands in BAASH"),
    ]:
        if key in keys:
            return image, alt
    return "ram", "The BAASH ram in ASCII art"

def head(key, offline=False):
    title, summary = META[key]
    url = ORIGIN + paths[key]
    image, alt = social_image(key)
    img = f"{ORIGIN}/media/{image}.png"
    kind = "website" if key in ("home", "install", "docs") else "article"
    meta = [f"<title>{escape(title)}</title>",
            f'<link rel="canonical" href="{url}">',
            '<link rel="icon" type="image/svg+xml" href="'+('data:image/svg+xml;base64,'+b64(favicon.encode()) if offline else '/favicon.svg')+'">']
    for name,value in {
        "description":summary, "og:site_name":"BAASH", "og:type":kind, "og:url":url,
        "og:title":title, "og:description":summary, "og:image":img, "og:image:alt":alt,
        "twitter:card":"summary_large_image", "twitter:title":title,
        "twitter:description":summary, "twitter:image":img, "twitter:image:alt":alt,
    }.items():
        attr = "property" if name.startswith("og:") else "name"
        meta.append(f'<meta {attr}="{name}" content="{escape(value)}">')
    # Public site ownership tags for the production origin only.
    if key == "home" and not offline:
        meta.extend(['<meta name="google-site-verification" content="Vq7rCncJXLfvtAwHOx0XsYFNDYBl94hYVKcHCdMOxgE">',
                     '<meta name="msvalidate.01" content="D680FBCED0FF736C5DDE9E9D1E66953D">'])
    page = {"@type":"TechArticle" if kind=="article" else "WebPage", "@id":url+"#page",
            "url":url, "name":title,"description":summary,"inLanguage":"en","image":img,
            "isPartOf":{"@id":ORIGIN+"/#website"},"about":{"@id":ORIGIN+"/#software"}}
    graph = [page]
    if key=="home":
        graph.extend([
            {"@type":"WebSite","@id":url+"#website","name":"BAASH","url":url,"alternateName":"BAASH Shell"},
            {"@type":"SoftwareApplication","@id":url+"#software","name":"BAASH","url":url,
             "alternateName":"Bourne Again Again SHell","description":summary,
             "applicationCategory":"DeveloperApplication","operatingSystem":["Windows","macOS","Linux"],
             "sameAs":REPO,"license":"https://www.gnu.org/licenses/gpl-3.0.html",
             "downloadUrl":ORIGIN+paths["install"],"isAccessibleForFree":True,
             "offers":{"@type":"Offer","price":"0","priceCurrency":"USD","url":ORIGIN+paths["install"]}}
        ])
    else:
        trail = [("BAASH","home")]
        if key not in ("docs","install"):
            trail.append(("Documentation","docs"))
        if key in ("report","script-cli"):
            trail.append(("BAASH Script","script"))
        trail.append((titles[key],key))
        page["headline"] = titles[key]
        page["breadcrumb"] = {"@id":url+"#breadcrumb"}
        graph.append({"@type":"BreadcrumbList","@id":url+"#breadcrumb","itemListElement":[
            {"@type":"ListItem","position":i,"name":label,"item":ORIGIN+paths[k]}
            for i,(label,k) in enumerate(trail,1)]})
    structured = compact({"@context":"https://schema.org","@graph":graph})
    return "\n".join(meta)+f'\n<script type="application/ld+json">{structured}</script>'

def plain(tag):
    return " ".join(re.sub(r"@i:\w+@", "", tag.get_text()).split())

def search_records(key, tree):
    for el in tree.find("article").find_all(recursive=False):
        if el.name in ("h1","h2"):
            record = {"title": titles[key], "sub":plain(el) if el.name=="h2" else "",
                      "hash":el.get("id","sec-"+key)[4:], "body":"", "terms":[]}
            yield record
        elif not {"crumb","pager"}.intersection(el.get("class",[])):
            rows = el.select("tr")
            text = "\n".join(" ".join(plain(td) for td in tr.select("th,td")) for tr in rows) if rows else plain(el)
            record["body"] += " " + text
            record["terms"].extend(t for node in el.select("code,strong,td:first-child") if len(t:=plain(node))<75)

titles = {key:title for key,title,_ in pages}
records, sections, contents = [], {}, {}
for key, html in guides.items():
    doc = BeautifulSoup(html, "html.parser")
    records.extend(search_records(key, doc))
    sections[key] = {h["id"].split("/",1)[1]:plain(h) for h in doc.select("h2")}
    assert len(sections[key])==len(doc.select("h2")), key
    del doc.article["hidden"]
    for h in doc.select("h2"):
        h["id"]=h["id"].split("/",1)[1]
    contents[key] = str(doc)

def make_link(m):
    key,_,anchor = m[1].partition("/")
    if key=="content" or key.startswith("i-"):
        return m[0]
    if key not in paths or (anchor and anchor not in sections[key]):
        raise ValueError(f"Unknown link {m[1]}")
    return 'href="'+paths[key]+("#"+anchor if anchor else "")+'"'

def render(key, offline=False):
    s=read("shell.html")
    if key=="home" and not offline:
        s=s[:s.index('<div id="manual"')]+s[s.index('</main>'):]
    menu=nav
    toc=""
    if key!="home":
        side=BeautifulSoup(nav,"html.parser")
        current=side.find("a",href="#"+key)
        current["aria-current"]="page"
        if current.parent.name=="details":
            current.parent["open"]=""
        menu=str(side)
        target='class="hdlink scriptlink"' if key in ("script","report","script-cli") else 'id="docslink"'
        s=s.replace(target,target+' aria-current="page"')
        toc='<strong>On this page</strong>'+''.join(
            f'<a href="#{key}/{slug}">{escape(text)}</a>' for slug,text in sections[key].items())
    if offline:
        styles='<style>'+css_inline+'</style>'
        scripts='<script>\n'+animation+'\n'+search_data+'\n'+app+'\n</script>\n<!-- Embedded font notices\n'+licenses+'\n-->'
    else:
        styles='<link rel="stylesheet" href="/assets/site.css">'
        files=(["portrait"] if key=="home" else [])+["search","app"]
        scripts='\n'.join(f'<script defer src="/assets/{f}.js"></script>' for f in files)
    for k,v in dict(HEAD=head(key,offline),STYLE=styles,SYMBOLS=symbols,LOGO=logo,
                    BODY='' if offline else (f' data-preview-tag="{preview}"' if key in ('windows','macos','linux','build') else '')+f' data-route="{key}"'+(' class="reading"' if key!='home' else ''),
                    HOME=home if key=="home" else '',HIDE=' hidden' if offline else '',
                    NAV=menu,TOC=toc,PAGES=''.join(guides.values()) if offline else contents.get(key,""),
                    SCRIPTS=scripts).items():
        s=s.replace('@'+k+'@',v)
    s=re.sub(r'@i:(\w+)@',r'<svg aria-hidden="true" class="ico"><use href="#i-\1"/></svg>',s)
    if not offline:
        s=re.sub(r'(?<=\s)href="#([^"]+)"',make_link,s)
        s=re.sub(r'((?:href|poster|src)=")media/',r'\1/media/',s)
    return s


app=read("app.js")
search_data="const routes="+compact(paths)+", records="+compact(records)+";"
animation=player+"\nconst portrait="+read("source.json").replace("<","\\u003c")+";"
css="".join(read(f+".css") for f in ("base","docs","modes","home"))
css_inline=css
licenses=""
for name,marker in [("spacegrotesk","SPACE"),("jetbrainsmono","JET"),("manrope","MAN")]:
    css_inline=css_inline.replace("@"+marker+"@",font(name))
    css=css.replace("data:font/woff2;base64,@"+marker+"@",name+".woff2")
    licenses+=read(name+".OFL.txt")+"\n"
    for suffix in (".woff2",".OFL.txt"):
        file=name+suffix
        (assets/file).write_bytes(Path(file).read_bytes())
write(assets/"site.css",css)
write(assets/"app.js",app)
write(assets/"search.js",search_data)
write(assets/"portrait.js",animation)
write(site/"favicon.svg",favicon)
(site/"media").mkdir(exist_ok=True)
for path in Path("media").iterdir():
    if path.suffix in (".png",".mp4"):
        (site/path).write_bytes(path.read_bytes())
sitemap=ET.Element("urlset",xmlns="http://www.sitemaps.org/schemas/sitemap/0.9")
for key,path in paths.items():
    write(site/path[1:]/"index.html",render(key))
    ET.SubElement(ET.SubElement(sitemap,"url"),"loc").text=ORIGIN+path
ET.indent(sitemap)
ET.ElementTree(sitemap).write(site/"sitemap.xml",encoding="utf-8",xml_declaration=True)
write(site/"robots.txt",f"User-agent: *\nAllow: /\nSitemap: {ORIGIN}/sitemap.xml\n")
# Keep the single-file manual for readers who open it directly without a server.
write(Path("index.html"),render("home",offline=True))
print(len(paths),"canonical pages in public/ and offline index.html")
