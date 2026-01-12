//! 分页值对象

use serde::{Deserialize, Serialize};

/// 分页请求
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PageRequest {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    #[serde(default)]
    pub sort_by: Option<String>,
    #[serde(default)]
    pub sort_order: SortOrder,
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    20
}

impl Default for PageRequest {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
            sort_by: None,
            sort_order: SortOrder::default(),
        }
    }
}

impl PageRequest {
    pub fn new(page: u32, page_size: u32) -> Self {
        Self {
            page: page.max(1),
            page_size: page_size.clamp(1, 100),
            sort_by: None,
            sort_order: SortOrder::default(),
        }
    }

    pub fn with_sort(mut self, sort_by: String, sort_order: SortOrder) -> Self {
        self.sort_by = Some(sort_by);
        self.sort_order = sort_order;
        self
    }

    pub fn offset(&self) -> u64 {
        ((self.page.saturating_sub(1)) * self.page_size) as u64
    }

    pub fn limit(&self) -> u64 {
        self.page_size as u64
    }
}

/// 排序方向
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    #[default]
    Asc,
    Desc,
}

/// 分页响应
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PageResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

impl<T> PageResponse<T> {
    pub fn new(items: Vec<T>, total: u64, page_request: &PageRequest) -> Self {
        let total_pages = ((total as f64) / (page_request.page_size as f64)).ceil() as u32;
        Self {
            items,
            total,
            page: page_request.page,
            page_size: page_request.page_size,
            total_pages,
        }
    }

    pub fn empty(page_request: &PageRequest) -> Self {
        Self {
            items: vec![],
            total: 0,
            page: page_request.page,
            page_size: page_request.page_size,
            total_pages: 0,
        }
    }

    pub fn map<U, F: FnMut(T) -> U>(self, f: F) -> PageResponse<U> {
        PageResponse {
            items: self.items.into_iter().map(f).collect(),
            total: self.total,
            page: self.page,
            page_size: self.page_size,
            total_pages: self.total_pages,
        }
    }

    pub fn has_next(&self) -> bool {
        self.page < self.total_pages
    }

    pub fn has_previous(&self) -> bool {
        self.page > 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_request() {
        let req = PageRequest::new(2, 10);
        assert_eq!(req.offset(), 10);
        assert_eq!(req.limit(), 10);
    }

    #[test]
    fn test_page_response() {
        let req = PageRequest::new(1, 10);
        let resp: PageResponse<i32> = PageResponse::new(vec![1, 2, 3], 25, &req);
        assert_eq!(resp.total_pages, 3);
        assert!(resp.has_next());
        assert!(!resp.has_previous());
    }
}
