#![no_std]
use aidoku::{
	Chapter, ContentRating, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider,
	Manga, MangaPageResult, MangaStatus, Page, PageContent, PageContext, Result, Source, Viewer,
	alloc::{String, Vec, string::ToString},
	imports::{
		html::{Document, Element},
		net::Request,
		std::send_partial_result,
	},
	prelude::*,
};

const BASE: &str = "https://zonatmo.org";

struct ZonaTmo;

fn get_html(url: &str) -> Result<Document> {
	Ok(Request::get(url)?.header("Referer", BASE).html()?)
}

fn absolute(url: &str) -> String {
	if url.starts_with("//") {
		format!("https:{url}")
	} else if url.starts_with('/') {
		format!("{BASE}{url}")
	} else {
		url.into()
	}
}

fn key_from_href(href: &str) -> String {
	href.trim_start_matches(BASE).trim_matches('/').into()
}

fn encode(input: &str) -> String {
	let mut out = String::new();
	for byte in input.bytes() {
		if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
			out.push(byte as char);
		} else {
			out.push_str(&format!("%{byte:02X}"));
		}
	}
	out
}

fn image_url(element: &Element) -> Option<String> {
	if let Some(url) = element.attr("data-src").or_else(|| element.attr("src")) {
		return Some(absolute(&url));
	}
	// covers may be set as a CSS background
	let style = element.attr("style")?;
	let start = style.find("url(")? + 4;
	let end = style[start..].find(')')? + start;
	Some(absolute(style[start..end].trim_matches(['\'', '"', ' '])))
}

fn texts(html: &Document, selector: &str) -> Vec<String> {
	html.select(selector)
		.map(|list| {
			list.filter_map(|e| e.text())
				.filter(|t| !t.is_empty())
				.collect()
		})
		.unwrap_or_default()
}

fn viewer_for(key: &str) -> Viewer {
	if key.contains("/manga/") {
		Viewer::RightToLeft
	} else {
		Viewer::Webtoon
	}
}

fn parse_status(text: &str) -> MangaStatus {
	let text = text.to_lowercase();
	if text.contains("en curso") || text.contains("publicándose") {
		MangaStatus::Ongoing
	} else if text.contains("completo") || text.contains("finalizado") {
		MangaStatus::Completed
	} else if text.contains("pausado") {
		MangaStatus::Hiatus
	} else if text.contains("cancelado") {
		MangaStatus::Cancelled
	} else {
		MangaStatus::Unknown
	}
}

impl Source for ZonaTmo {
	fn new() -> Self {
		Self
	}

	fn get_search_manga_list(
		&self,
		query: Option<String>,
		page: i32,
		_filters: Vec<FilterValue>,
	) -> Result<MangaPageResult> {
		let mut url = format!("{BASE}/biblioteca?page={page}");
		if let Some(query) = query {
			url.push_str("&title=");
			url.push_str(&encode(query.trim()));
		}
		let html = get_html(&url)?;

		let mut entries: Vec<Manga> = Vec::new();
		let cards = html.select("#library-grid .element, a.element");
		for card in cards.into_iter().flatten() {
			let Some(href) = card
				.attr("href")
				.or_else(|| card.select_first("a")?.attr("href"))
			else {
				continue;
			};
			let key = key_from_href(&href);
			if !key.starts_with("library/") || entries.iter().any(|m| m.key == key) {
				continue;
			}

			let title = card
				.select_first("h4")
				.and_then(|h| h.attr("title").or_else(|| h.text()))
				.filter(|t| !t.is_empty())
				.unwrap_or_else(|| {
					key.rsplit('/').next().unwrap_or_default().replace('-', " ")
				});
			let cover = card
				.select_first(".cover-bg-img")
				.and_then(|e| image_url(&e))
				.or_else(|| card.select_first("img").and_then(|e| image_url(&e)))
				.or_else(|| {
					// some themes declare the background in an inline <style>
					let style = card.select_first("style")?.data()?;
					let start = style.find("url(")? + 4;
					let end = style[start..].find(')')? + start;
					Some(absolute(style[start..end].trim_matches(['\'', '"', ' '])))
				});

			entries.push(Manga {
				url: Some(format!("{BASE}/{key}")),
				viewer: viewer_for(&key),
				key,
				title,
				cover,
				..Default::default()
			});
		}

		let has_next_page = html.select_first("a[rel=next]").is_some();
		Ok(MangaPageResult {
			entries,
			has_next_page,
		})
	}

	fn get_manga_update(
		&self,
		mut manga: Manga,
		needs_details: bool,
		needs_chapters: bool,
	) -> Result<Manga> {
		let url = format!("{BASE}/{}", manga.key);
		let html = get_html(&url)?;

		if needs_details {
			if let Some(title) = texts(&html, "h1.zt-hd__title, h1").into_iter().next() {
				manga.title = title;
			}
			if let Some(cover) = html
				.select_first(".zt-hd__cover img, .zt-hd__poster img, .book-thumbnail")
				.and_then(|e| image_url(&e))
			{
				manga.cover = Some(cover);
			}
			manga.description = texts(&html, "#manga-synopsis").into_iter().next();

			let tags = texts(&html, "a.zt-hd__genre");
			let mature = tags.iter().any(|t| {
				let t = t.to_lowercase();
				t == "ecchi" || t == "adulto" || t == "hentai" || t == "smut"
			});
			manga.content_rating = if mature {
				ContentRating::Suggestive
			} else {
				ContentRating::Safe
			};
			manga.tags = Some(tags);

			let authors = texts(&html, "a[href*=\"filter_by=author\"]");
			if !authors.is_empty() {
				manga.authors = Some(authors);
			}

			let info = texts(&html, ".zt-hd__info, .zt-hd__meta, .zt-hd__stats").join(" ");
			manga.status = parse_status(&info);
			manga.viewer = viewer_for(&manga.key);
			manga.url = Some(url);

			if needs_chapters {
				send_partial_result(&manga);
			}
		}

		if needs_chapters {
			let mut chapters: Vec<Chapter> = Vec::new();
			for item in html.select("li.upload-link").into_iter().flatten() {
				let Some(href) = item
					.select_first("a[href*=\"view_uploads\"]")
					.and_then(|a| a.attr("href"))
				else {
					continue;
				};
				let Some(id) = href.trim_end_matches('/').rsplit('/').next() else {
					continue;
				};
				let chapter_number = item
					.attr("data-chapter-number")
					.and_then(|n| n.trim().parse::<f32>().ok());
				let title = if chapter_number.is_none() {
					item.text()
				} else {
					None
				};
				chapters.push(Chapter {
					key: id.to_string(),
					title,
					chapter_number,
					url: Some(format!("{BASE}/view_uploads/{id}")),
					language: Some("es".into()),
					..Default::default()
				});
			}
			if chapters.is_empty() {
				bail!("No se encontraron capítulos");
			}
			manga.chapters = Some(chapters);
		}

		Ok(manga)
	}

	fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
		let html = get_html(&format!("{BASE}/view_uploads/{}", chapter.key))?;
		let pages: Vec<Page> = html
			.select("img")
			.into_iter()
			.flatten()
			.filter_map(|img| image_url(&img))
			.filter(|url| url.contains("/chapters/"))
			.map(|url| Page {
				content: PageContent::url(url),
				..Default::default()
			})
			.collect();
		if pages.is_empty() {
			bail!("No se encontraron páginas");
		}
		Ok(pages)
	}
}

impl ImageRequestProvider for ZonaTmo {
	fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
		Ok(Request::get(url)?.header("Referer", "https://zonatmo.org/"))
	}
}

impl DeepLinkHandler for ZonaTmo {
	fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
		let path = key_from_href(&url);
		if path.starts_with("library/") {
			return Ok(Some(DeepLinkResult::Manga { key: path }));
		}
		if let Some(id) = path.strip_prefix("view_uploads/") {
			let html = get_html(&format!("{BASE}/{path}"))?;
			if let Some(href) = html
				.select_first("a[href*=\"/library/\"]")
				.and_then(|a| a.attr("href"))
			{
				return Ok(Some(DeepLinkResult::Chapter {
					manga_key: key_from_href(&href),
					key: id.into(),
				}));
			}
		}
		Ok(None)
	}
}

register_source!(ZonaTmo, ImageRequestProvider, DeepLinkHandler);
