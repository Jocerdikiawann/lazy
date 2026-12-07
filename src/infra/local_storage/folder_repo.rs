use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::Row;

use crate::{
    domain::{
        folder_model::FolderModel, request_model::RequestSavedModel, workspace_tree::WorkspaceTree,
    },
    enums::auth_config::AuthConfig,
    infra::local_storage::sqlite_repo::SqliteRepository,
};

#[async_trait]
pub trait FolderRepository {
    async fn save_folder(&self, name: &str, parent_id: Option<i64>) -> Result<i64, String>;
    async fn delete_folder(&self, id: i64) -> Result<(), String>;
    async fn rename_folder(&self, id: Option<i64>, name: &str) -> Result<(), sqlx::Error>;

    async fn fetch_workspace_tree(&self) -> Result<WorkspaceTree, String>;
}

#[async_trait]
impl FolderRepository for SqliteRepository {
    async fn rename_folder(&self, id: Option<i64>, name: &str) -> Result<(), sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE folders
            SET name = ?1
            WHERE id = ?2
            "#,
        )
        .bind(name)
        .bind(id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            tracing::error!("failed rename folder {:?}", result);
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(())
    }

    async fn save_folder(&self, name: &str, parent_id: Option<i64>) -> Result<i64, String> {
        let result = sqlx::query("INSERT INTO folders (name, parent_id) VALUES (?, ?)")
            .bind(name)
            .bind(parent_id)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("failed save folder : {:?}", e);
                e.to_string()
            })?;

        Ok(result.last_insert_rowid())
    }

    async fn delete_folder(&self, id: i64) -> Result<(), String> {
        let result = sqlx::query("DELETE FROM folders WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("failed delete folder {id}: {e}");
                e.to_string()
            })?;

        if result.rows_affected() == 0 {
            return Err(format!("Folder {id} no longer exists"));
        }

        Ok(())
    }

    async fn fetch_workspace_tree(&self) -> Result<WorkspaceTree, String> {
        let folder_rows = sqlx::query("SELECT id, parent_id, name FROM folders")
            .fetch_all(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("failed get folder row : {:?}", e);
                e.to_string()
            })?;

        let request_rows = sqlx::query("SELECT * FROM requests")
            .fetch_all(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("failed get request row : {:?}", e);
                e.to_string()
            })?;

        let mut requests_by_folder: HashMap<Option<i64>, Vec<RequestSavedModel>> = HashMap::new();
        for row in request_rows {
            let folder_id: Option<i64> = row.get("folder_id");
            let response: Option<String> = row.get("response");
            let req = RequestSavedModel {
                id: Some(row.get("id")),
                folder_id,
                name: row.get("name"),
                method: row.get("method"),
                url: row.get("url"),
                headers: serde_json::from_str(row.get("headers")).unwrap_or_default(),
                params: serde_json::from_str(row.get("params")).unwrap_or_default(),
                auth: serde_json::from_str(row.get("auth")).unwrap_or(AuthConfig::None),
                body: row.get("body"),
                response,
            };
            requests_by_folder.entry(folder_id).or_default().push(req);
        }

        let root_requests = requests_by_folder.remove(&None).unwrap_or_default();

        struct RawFolder {
            id: i64,
            parent_id: Option<i64>,
            name: String,
        }

        let raw_folders: Vec<RawFolder> = folder_rows
            .into_iter()
            .map(|r| RawFolder {
                id: r.get("id"),
                parent_id: r.get("parent_id"),
                name: r.get("name"),
            })
            .collect();

        fn build_node(
            parent_id: Option<i64>,
            raw_folders: &[RawFolder],
            requests_by_folder: &mut HashMap<Option<i64>, Vec<RequestSavedModel>>,
        ) -> Vec<FolderModel> {
            let mut nodes = Vec::new();

            for f in raw_folders.iter().filter(|f| f.parent_id == parent_id) {
                let subfolders = build_node(Some(f.id), raw_folders, requests_by_folder);
                let requests = requests_by_folder.remove(&Some(f.id)).unwrap_or_default();

                nodes.push(FolderModel {
                    id: Some(f.id),
                    parent_id: f.parent_id,
                    name: f.name.clone(),
                    subfolders,
                    requests,
                });
            }

            nodes
        }

        let root_folders = build_node(None, &raw_folders, &mut requests_by_folder);

        Ok(WorkspaceTree {
            folders: root_folders,
            requests: root_requests,
        })
    }
}
