#### RUN DB
```
docker run --name axum_db -e POSTGRES_USER=myuser -e POSTGRES_PASSWORD=mypwd -e POSTGRES_DB=mydb -p 5432:5432 -v postgres_data:/var/lib/postgresql/data -d postgres:17
```

Find the actual volume on localhost

```
docker volume inspect postgres_data
```

#### CONNECT TO DB
```
docker exec -it axum_db psql -U myuser -d mydb
```
`/var/lib/docker/volumes/postgres_data/_data`

#### Mental Model For SeaORM concepts

Entity  (Uses EntityTrait)
  ↓
"What table/query am I working with?"

Model
  ↓
"What row did I retrieve?"

ActiveModel  (Uses ActiveModelTrait)
  ↓
"What row do I want to insert/update?"

Which columns ?
  ↓
Individual fields of type ActiveValue.
ActiveValue has three states:
- Set: Value to be saved
- NotSet: No value provided
- Unchanged: Value hasn’t changed

#### Migrations

##### Create initial migration folder structure
```
sea-orm-cli migrate init
```

##### Create table first migration
Update dependencies in migration folder toml file
```
sea-orm-cli migrate generate create_table
```
Delete initial older file
Add details in newly created file

##### Run migration
Create .env file with DATABASE_URL for cli to detect DB details

```
sea-orm-cli migrate up
```

Optionally:
Check Status
```
sea-orm-cli migrate status
```

Rollback
```
sea-orm-cli migrate down
```


##### Generate entities
```
sea-orm-cli generate entities -o src/entities
```

====================================================
##### DOUBTS

ok_or

map()
.unwrap_or()

map_err
